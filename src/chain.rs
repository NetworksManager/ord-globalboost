use {super::*, clap::ValueEnum, ordinals::COIN_VALUE};

#[derive(Default, ValueEnum, Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Chain {
  #[default]
  #[value(alias("main"))]
  Mainnet,
  Regtest,
  Signet,
  #[value(alias("test"))]
  Testnet,
  Testnet4,
}

impl Chain {
  pub(crate) fn network(self) -> Network {
    self.into()
  }

  pub(crate) fn bech32_hrp(self) -> KnownHrp {
    match self {
      Self::Mainnet => KnownHrp::Mainnet,
      Self::Regtest => KnownHrp::Regtest,
      Self::Signet | Self::Testnet | Self::Testnet4 => KnownHrp::Testnets,
    }
  }

  pub(crate) fn default_rpc_port(self) -> u16 {
    match self {
      Self::Mainnet => 8225,
      Self::Regtest => 18443,
      Self::Signet => 38225,
      Self::Testnet => 18225,
      Self::Testnet4 => 48332,
    }
  }

  pub(crate) fn inscription_content_size_limit(self) -> Option<usize> {
    match self {
      Self::Mainnet | Self::Regtest => None,
      Self::Testnet | Self::Testnet4 | Self::Signet => Some(1024),
    }
  }

  pub(crate) fn first_inscription_height(self) -> u32 {
    match self {
      // Taproot `min_activation_height` in GlobalBoost Core. Inscriptions need
      // taproot, so there are none before it.
      Self::Mainnet => 443000,
      Self::Regtest => 0,
      Self::Signet => 0,
      Self::Testnet => 0,
      Self::Testnet4 => 0,
    }
  }

  pub(crate) fn first_rune_height(self) -> u32 {
    Rune::first_rune_height(self.into())
  }

  pub(crate) fn jubilee_height(self) -> u32 {
    match self {
      // Same as Bitcoin on purpose: ord-globalboost and Ordpool GlobalBoost both
      // number inscriptions with this height.
      Self::Mainnet => 824544,
      Self::Regtest => 110,
      Self::Signet => 175392,
      Self::Testnet => 2544192,
      Self::Testnet4 => 0,
    }
  }

  pub(crate) fn subsidy_halving_interval(self) -> u32 {
    match self {
      Self::Mainnet | Self::Signet => 240_000,
      Self::Testnet | Self::Testnet4 => SUBSIDY_HALVING_INTERVAL,
      Self::Regtest => 150,
    }
  }

  /// Mirrors `GetBlockSubsidy` in GlobalBoost Core. The updater uses this to
  /// follow inscriptions that are spent as fees into the coinbase.
  pub(crate) fn subsidy(self, height: Height) -> u64 {
    const EARLY_REWARD_END: u32 = 17_291;

    let halvings = height.n() / self.subsidy_halving_interval();

    if height.n() == 0 {
      // The genesis output pays more than `GetBlockSubsidy(0)`. The updater
      // subtracts coinbase outputs from this, so it must not be smaller.
      367 * COIN_VALUE
    } else if halvings >= 64 {
      0
    } else if height.n() < EARLY_REWARD_END {
      347 * COIN_VALUE
    } else {
      (50 * COIN_VALUE) >> halvings
    }
  }

  pub(crate) fn genesis_block(self) -> Block {
    bitcoin::blockdata::constants::genesis_block(self.network())
  }

  pub(crate) fn genesis_coinbase_outpoint(self) -> OutPoint {
    OutPoint {
      txid: self.genesis_block().coinbase().unwrap().compute_txid(),
      vout: 0,
    }
  }

  pub(crate) fn address_from_script(self, script: &Script) -> Result<Address, SnafuError> {
    Address::from_script(script, self.network()).snafu_context(error::AddressConversion)
  }

  pub(crate) fn join_with_data_dir(self, data_dir: impl AsRef<Path>) -> PathBuf {
    match self {
      Self::Mainnet => data_dir.as_ref().to_owned(),
      Self::Regtest => data_dir.as_ref().join("regtest"),
      Self::Signet => data_dir.as_ref().join("signet"),
      Self::Testnet => data_dir.as_ref().join("testnet3"),
      Self::Testnet4 => data_dir.as_ref().join("testnet4"),
    }
  }
}

impl From<Chain> for Network {
  fn from(chain: Chain) -> Network {
    match chain {
      Chain::Mainnet => Network::Bitcoin,
      Chain::Regtest => Network::Regtest,
      Chain::Signet => Network::Signet,
      Chain::Testnet => Network::Testnet,
      Chain::Testnet4 => Network::Testnet4,
    }
  }
}

impl Display for Chain {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(
      f,
      "{}",
      match self {
        Self::Mainnet => "mainnet",
        Self::Regtest => "regtest",
        Self::Signet => "signet",
        Self::Testnet => "testnet",
        Self::Testnet4 => "testnet4",
      }
    )
  }
}

impl FromStr for Chain {
  type Err = SnafuError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "mainnet" => Ok(Self::Mainnet),
      "regtest" => Ok(Self::Regtest),
      "signet" => Ok(Self::Signet),
      "testnet" => Ok(Self::Testnet),
      "testnet4" => Ok(Self::Testnet4),
      _ => Err(SnafuError::InvalidChain {
        chain: s.to_string(),
      }),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn globalboost_genesis_blocks_match_core() {
    #[track_caller]
    fn case(chain: Chain, hash: &str) {
      let block = chain.genesis_block();
      assert_eq!(block.block_hash().to_string(), hash);
      assert_eq!(
        block.header.merkle_root.to_string(),
        "acd715d33d3288f616bfe281819a4d84bdea206b8c06088eec584095f5de891c"
      );
      assert!(block.check_merkle_root());
    }

    let main = "2e28050194ad73f2405394d2f081361a23c2df8904ec7f026a018bbe148d5adf";
    let regtest = "9d78dbf0deeb8c66bf816db67d551e5f537d410de22e0e962836efc819bc35c3";
    case(Chain::Mainnet, main);
    case(Chain::Testnet, main);
    case(Chain::Regtest, regtest);
    case(Chain::Signet, regtest);
  }

  #[test]
  fn globalboost_addresses() {
    #[track_caller]
    fn case(chain: Chain, script: &str, address: &str) {
      let script = ScriptBuf::from_hex(script).unwrap();
      assert_eq!(
        chain.address_from_script(&script).unwrap().to_string(),
        address
      );
      assert_eq!(
        address
          .parse::<Address<NetworkUnchecked>>()
          .unwrap()
          .require_network(chain.network())
          .unwrap()
          .script_pubkey(),
        script,
      );
    }

    let zeros = "00".repeat(20);
    let p2pkh = format!("76a914{zeros}88ac");
    let p2sh = format!("a914{zeros}87");
    case(Chain::Mainnet, &p2pkh, "Xz2SpMxBftgTyNjftJeYLexaTqqdn8nnGv");
    case(Chain::Mainnet, &p2sh, "xvyqs6S3h5QngFP3QKJJQRqMV7p7sd48cU");

    let p2tr = format!(
      "5120{}",
      "79be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798"
    );
    let script = ScriptBuf::from_hex(&p2tr).unwrap();
    for (chain, prefix) in [(Chain::Mainnet, "gb1p"), (Chain::Regtest, "gbrt1p")] {
      let address = chain.address_from_script(&script).unwrap().to_string();
      assert!(address.starts_with(prefix), "{address}");
      case(chain, &p2tr, &address);
    }
  }

  #[test]
  fn bitcoin_addresses_are_rejected() {
    for address in [
      "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4",
      "bc1p2wsldez5mud2yam29q22wgfh9439spgduvct83k3pm50fcxa5dps59h4z5",
      "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa",
      "3P14159f73E4gFr7JterCCQh9QjiTjiZrG",
    ] {
      assert!(
        address.parse::<Address<NetworkUnchecked>>().is_err(),
        "{address}"
      );
    }
  }

  #[test]
  fn globalboost_subsidy() {
    for chain in [
      Chain::Mainnet,
      Chain::Testnet,
      Chain::Signet,
      Chain::Regtest,
    ] {
      let genesis_output = chain.genesis_block().txdata[0].output[0].value;
      assert_eq!(chain.subsidy(Height(0)), genesis_output.to_sat());
    }

    #[track_caller]
    fn case(height: u32, subsidy: u64) {
      assert_eq!(Chain::Mainnet.subsidy(Height(height)), subsidy, "{height}");
    }

    case(0, 367 * COIN_VALUE);
    case(1, 347 * COIN_VALUE);
    case(17_290, 347 * COIN_VALUE);
    case(17_291, 50 * COIN_VALUE);
    case(239_999, 50 * COIN_VALUE);
    case(240_000, 25 * COIN_VALUE);
    case(480_000, 1_250_000_000);
    case(610_825, 1_250_000_000);
    case(240_000 * 64, 0);
  }

  #[test]
  fn from_str() {
    assert_eq!("mainnet".parse::<Chain>().unwrap(), Chain::Mainnet);
    assert_eq!("regtest".parse::<Chain>().unwrap(), Chain::Regtest);
    assert_eq!("signet".parse::<Chain>().unwrap(), Chain::Signet);
    assert_eq!("testnet".parse::<Chain>().unwrap(), Chain::Testnet);
    assert_eq!("testnet4".parse::<Chain>().unwrap(), Chain::Testnet4);
    assert_eq!(
      "foo".parse::<Chain>().unwrap_err().to_string(),
      "Invalid chain `foo`"
    );
  }
}
