# Quick Deployment Commands for Testnet Conway

Quick reference for deploying to Testnet Conway.

## 🚀 One-Time Setup

```bash
# Set environment variables
export LINERA_WALLET="$HOME/.config/wallet.json"
export LINERA_KEYSTORE="$HOME/.config/keystore.json"
export LINERA_STORAGE="rocksdb:$HOME/.config/wallet.db"

# Initialize wallet for Testnet Conway
linera wallet init --faucet https://faucet.testnet-conway.linera.net

# Request chain from Testnet Conway
linera wallet request-chain --faucet https://faucet.testnet-conway.linera.net

# Save your Chain ID and Owner ID (from output above)
# Example:
# CHAIN_ID=e476187f6ddfeb9d588c7b45d3df334d5501d6499b3f9ad5595cae86cce16a650
# OWNER_ID=a1b2c3d4e5f6...
```

## 🔨 Build & Deploy

```bash
# Build WASM modules
cargo build --release --target wasm32-unknown-unknown

# Publish modules to Testnet Conway
MODULE_ID=$(linera publish-module \
    target/wasm32-unknown-unknown/release/gm_contract.wasm \
    target/wasm32-unknown-unknown/release/gm_service.wasm)

# Save Module ID (from output above)
echo "Module ID: $MODULE_ID"

# Create application on Testnet Conway
APP_ID=$(linera create-application "$MODULE_ID" "$CHAIN_ID" --json-argument '{}')

# Save Application ID (from output above)
echo "Application ID: $APP_ID"
```

## 🏃 Run Service

```bash
# Make sure environment variables are set
export LINERA_WALLET="$HOME/.config/wallet.json"
export LINERA_KEYSTORE="$HOME/.config/keystore.json"
export LINERA_STORAGE="rocksdb:$HOME/.config/wallet.db"

# Start service (connects to Testnet Conway)
linera service --port 8080
```

## 🖥️ Run Frontend

```bash
# Navigate to frontend directory
cd web-frontend

# Create .env file
cat > .env << EOF
VITE_CHAIN_ID=YOUR_CHAIN_ID_HERE
VITE_APP_ID=YOUR_APP_ID_HERE
VITE_OWNER_ID=YOUR_OWNER_ID_HERE
VITE_PORT=8080
VITE_HOST=localhost
EOF

# Edit .env file with your actual values
# Then install and run
npm install
npm run dev
```

## ✅ Verify Deployment

```bash
# Show wallet info
linera wallet show

# Query application
linera query-application "$APP_ID" "$CHAIN_ID"

# Test GraphQL endpoint
curl http://localhost:8080/chains/$CHAIN_ID/applications/$APP_ID
```

## 📝 Save These Values!

**Important**: Save these values from deployment:
- **Chain ID**: `e476187f6ddfeb9d588c7b45d3df334d5501d6499b3f9ad5595cae86cce16a650`
- **Owner ID**: `a1b2c3d4e5f6...`
- **Module ID**: `e476187f6ddfeb9d588c7b45d3df334d5501d6499b3f9ad5595cae86cce16a650`
- **Application ID**: `e476187f6ddfeb9d588c7b45d3df334d5501d6499b3f9ad5595cae86cce16a650`

## 🌐 Access Application

Open in browser:
```
http://localhost:3000/<CHAIN_ID>?app=<APP_ID>&owner=<OWNER_ID>&port=8080
```

## 🔍 Troubleshooting

**Build fails?**
```bash
# Check Rust version
rustc --version

# Update Rust
rustup update stable

# Clean and rebuild
cargo clean
cargo build --release --target wasm32-unknown-unknown
```

**Can't connect to Testnet Conway?**
```bash
# Verify wallet is for Testnet Conway
linera wallet show

# Check environment variables
echo $LINERA_WALLET
echo $LINERA_KEYSTORE
echo $LINERA_STORAGE

# Make sure using Testnet Conway faucet
# Should be: https://faucet.testnet-conway.linera.net
```

**Service doesn't start?**
```bash
# Verify environment variables are set
export LINERA_WALLET="$HOME/.config/wallet.json"
export LINERA_KEYSTORE="$HOME/.config/keystore.json"
export LINERA_STORAGE="rocksdb:$HOME/.config/wallet.db"

# Check port 8080 is available
# On Linux/Mac: lsof -i :8080
# On Windows: netstat -ano | findstr :8080
```

## 📚 Full Documentation

For detailed instructions, see:
- **[TESTNET_CONWAY_DEPLOYMENT.md](TESTNET_CONWAY_DEPLOYMENT.md)** - Complete deployment guide
- **[DEPLOYMENT_CHECKLIST.md](DEPLOYMENT_CHECKLIST.md)** - Submission checklist
- **[README.md](README.md)** - Project overview

---

**Quick Tip**: Save all IDs in a text file for easy reference!
