# ord for GlobalBoost (BSTY)

This is the official `ordinals/ord` 0.29.2 adapted to GlobalBoost. It reads `gb1...` and legacy `X/Y/x/y` addresses, works with GlobalBoost Core 25, and writes standard ord inscriptions that Ordpool GlobalBoost indexes.

It is installed as `ord-globalboost` so that it never gets mixed up with a Bitcoin `ord` on the same machine. This build only speaks GlobalBoost and rejects Bitcoin addresses.

The commands below use the cookie path of the Docker node in [ordpool-globalboost](https://github.com/NetworksManager/ordpool-globalboost). If you run GlobalBoost Core directly on Linux, use `~/.globalboost/.cookie` instead, written out as a full path.

## 1. Check the node first

`ord` needs three things from the node: a wallet, `txindex=1`, and no pruning.

```bash
COOKIE=/var/lib/docker/volumes/ordpool-globalboost_bstydata/_data/.cookie

# Should list a wallet called "ord"
curl -s --user "$(sudo cat $COOKIE)" --data '{"method":"listwalletdir"}' http://127.0.0.1:8225/

# Should show "txindex" with "synced":true
curl -s --user "$(sudo cat $COOKIE)" --data '{"method":"getindexinfo"}' http://127.0.0.1:8225/
```

If the first command answers `Method not found`, the node was built without a wallet. The node image in the `ordpool-globalboost` repository is built that way. Go to section 5 before anything else.

If it answers but there is no `ord` in the list, the funded wallet is in a different GlobalBoost Core. Either point the commands below at that node, or restore the wallet here from its recovery words (section 4).

## 2. Install

```bash
curl -LO https://github.com/NetworksManager/ord-globalboost/releases/download/v0.29.2-globalboost.1/ord-globalboost-0.29.2-linux-x86_64.tar.gz
tar xzf ord-globalboost-0.29.2-linux-x86_64.tar.gz
sha256sum -c SHA256SUMS
sudo install -m 755 ord-globalboost /usr/local/bin/ord-globalboost
ord-globalboost --version      # ord 0.29.2+globalboost.1
```

It runs on 64-bit Intel/AMD Linux with glibc 2.28 or newer (Ubuntu 20.04, Debian 10 and later).

## 3. Start the ord server

The wallet asks a local `ord server` which coins hold inscriptions, so that it never spends one by accident. Create `/etc/systemd/system/ord-globalboost.service`:

```ini
[Unit]
Description=ord server for GlobalBoost
After=docker.service

[Service]
ExecStart=/usr/local/bin/ord-globalboost --bitcoin-rpc-url 127.0.0.1:8225 --cookie-file /var/lib/docker/volumes/ordpool-globalboost_bstydata/_data/.cookie --data-dir /var/lib/ord-globalboost server --address 127.0.0.1 --http-port 8080
Restart=on-failure
RestartSec=10

[Install]
WantedBy=multi-user.target
```

```bash
sudo systemctl daemon-reload
sudo systemctl enable --now ord-globalboost
journalctl -u ord-globalboost -f
```

The first start indexes the chain. It only reads headers up to block 443,000 (where Taproot starts), then full blocks. The server answers at http://127.0.0.1:8080 and is not reachable from outside. Port 8080 is used because Ordpool's web server already holds port 80.

Restart this service whenever the node restarts, because the node writes a new cookie each time:

```bash
sudo systemctl restart ord-globalboost
```

## 4. Wallet commands

Define this once per shell (or put it in `~/.bashrc`):

```bash
ordg() {
  sudo /usr/local/bin/ord-globalboost \
    --bitcoin-rpc-url 127.0.0.1:8225 \
    --cookie-file /var/lib/docker/volumes/ordpool-globalboost_bstydata/_data/.cookie \
    --data-dir /var/lib/ord-globalboost \
    wallet --server-url http://127.0.0.1:8080 "$@"
}
```

No `ord` wallet yet? Create one. It prints 12 recovery words, once. Write them down and keep them offline:

```bash
ordg create
```

Everyday commands:

```bash
# Balance, in boosts (100,000,000 = 1 BSTY). "cardinal" is spendable, "ordinal" holds inscriptions
ordg balance

# New receive address (gb1p...)
ordg receive

# Inscribe text. --dry-run shows the cost and sends nothing
echo 'Hello from GlobalBoost Ordinals' > hello.txt
ordg inscribe --fee-rate 2 --file hello.txt --dry-run
ordg inscribe --fee-rate 2 --file hello.txt

# Inscribe HTML
ordg inscribe --fee-rate 2 --file page.html

# With JSON metadata
ordg inscribe --fee-rate 2 --file page.html --json-metadata meta.json

# List your inscriptions, and send one
ordg inscriptions
ordg send --fee-rate 2 gb1p... <INSCRIPTION_ID>
```

The file extension sets the content type (`.txt`, `.html`, `.png`, `.svg`, `.json` and so on). An inscription shows up once its reveal transaction is mined, at `https://ordpool.globalboost.ai/inscription/<INSCRIPTION_ID>`.

A different wallet name goes before the command: `wallet --name other --server-url ...`.

Restore a wallet from its 12 words (the wallet name must not exist on this node yet). This asks for the words, so they stay out of your shell history:

```bash
ordg restore --from mnemonic
```

## 5. If the node has no wallet or no txindex

**Only `txindex` is missing** (`getindexinfo` answers `"result":{}`): add it to the node's own config file and restart the node.

```bash
CONF=/var/lib/docker/volumes/ordpool-globalboost_bstydata/_data/globalboost.conf
sudo grep -qs '^txindex=1' $CONF || printf '\ntxindex=1\n' | sudo tee -a $CONF > /dev/null
cd ~/ordpool-globalboost && docker compose --profile node restart -t 300 globalboostd
```

Wait until `getindexinfo` shows `"synced":true`, then start or restart `ord-globalboost`.

**The node has no wallet** (`Method not found`): run this in the `ordpool-globalboost` folder. It rebuilds the bundled node with wallet support. The synced chain in the volume is kept.

```bash
cp deploy/globalboostd/Dockerfile deploy/globalboostd/Dockerfile.bak
sed -i -e 's/--disable-wallet/--enable-wallet --with-sqlite=yes --without-bdb/' \
       -e 's/libevent-dev libboost-dev git/libevent-dev libboost-dev libsqlite3-dev git/' \
       -e 's/install -y --no-install-recommends libevent-2.1-7t64/install -y --no-install-recommends libsqlite3-0 libevent-2.1-7t64/' \
       deploy/globalboostd/Dockerfile
```

Then create `docker-compose.override.yml`. If you already have one that publishes port 8225, only add the `-txindex=1` line to your command list:

```yaml
services:
  globalboostd:
    command:
      - -server=1
      - -rpcbind=0.0.0.0
      - -rpcallowip=0.0.0.0/0
      - -rpcport=8225
      - -printtoconsole=1
      - -dbcache=1000
      - -txindex=1
    ports:
      - "127.0.0.1:8225:8225"
```

```bash
docker compose --profile node up -d --build globalboostd
sudo systemctl restart ord-globalboost
```

**Security.** The public explorer's API container can read this node's cookie. Without a wallet that only exposes chain data. With a wallet, anyone who breaks into the explorer could spend from it. Keep only the BSTY you need for inscribing in this wallet, or run a second node with its own data folder for `ord`.

## 6. Good to know

- **Wait for a block between payments.** After `ordg send <address> <amount>`, a second one before the first confirms can end with `panicked ... not found in utxos`. The payment **has been sent** at that point, so do not send it again. This is a bug in upstream `ord`.
- **One coin, one inscription per block.** With a single coin in the wallet, the next `inscribe` says `no cardinal utxos` until the last one confirms. Fund the wallet with several smaller payments to inscribe several in a row.
- **`ord server` is N blocks behind.** This is normal for about 5 seconds after a new block. Run the command again.
- **Negative numbers.** Until block 824,544, ord numbers some inscriptions as "cursed" (-1, -2, ...): children made with `--parent`, metadata over 520 bytes, and reinscriptions. They are valid, and Ordpool numbers them the same way.
- **Do not spend from this wallet with `globalboost-cli` or a GUI.** GlobalBoost Core does not know which coins hold inscriptions.
- **Not supported:** `--index-sats` is refused, because ord's boost numbering is built around Bitcoin's block rewards. For the same reason ignore the offline commands `epochs`, `parse`, `subsidy`, `supply` and `traits`. Ordpool shows correct boost numbers, and the rarity charms that depend on them (`coin`, `uncommon` and so on). Runes stay off until block 840,000, as in upstream.

## 7. What was changed

| Setting | Bitcoin | GlobalBoost | Where |
|---|---|---|---|
| Bech32 prefix | `bc` | `gb` (`gbrt` on regtest) | `vendor/bitcoin` |
| P2PKH / P2SH version | 0 / 5 | 77 / 139 | `vendor/bitcoin` |
| Genesis block | Bitcoin's | GlobalBoost's, checked against Core's hashes | `vendor/bitcoin` |
| RPC port | 8332 | 8225 | `src/chain.rs` |
| First inscription height | 767,430 | 443,000 (Taproot start) | `src/chain.rs` |
| Block reward | 50, halving every 210,000 | 347 below block 17,291, then 50, halving every 240,000 | `src/chain.rs` |
| Jubilee height | 824,544 | 824,544 (kept, to match Ordpool) | `src/chain.rs` |
| Minimum Core version | 28.0 | 25.0 | `src/wallet.rs` |
| Default folders | `~/.bitcoin`, `ord` | `~/.globalboost`, `ord-globalboost` | `src/settings.rs` |

The addresses live in the `rust-bitcoin` library, not in ord, which is why a copy of that library is included and patched. The inscription envelope code is untouched. One later upstream commit (#4597, per-chain block rewards) is included.

## 8. Build from source

From a clone of this repository, or from the unpacked source archive:

```bash
cargo build --release      # needs Rust 1.95 or newer; result: target/release/ord
```

`cargo test` reports many failures here, and that is expected: upstream's mock chain pays Bitcoin's 50 coin block reward, while this build uses GlobalBoost's. With only the genesis block and rewards switched back to Bitcoin's, 778 unit tests and all 346 integration tests pass. The only two failures are the GlobalBoost genesis and reward tests, which pass on the real code (`cargo test --lib chain::tests`). Ten Satscard tests are skipped, because Satscards are Bitcoin cards.

`globalboost.patch` in the source folder holds every change, without the unmodified library import.
