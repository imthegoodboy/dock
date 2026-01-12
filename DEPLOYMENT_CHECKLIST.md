# Deployment Checklist for Testnet Conway

This checklist helps you verify everything is ready for submission.

## ✅ Pre-Deployment Checks

- [ ] **Rust is installed** (check with `rustc --version`)
- [ ] **Linera SDK is installed** (check with `linera --version`)
- [ ] **WASM target is installed** (`rustup target list | grep wasm32-unknown-unknown`)
- [ ] **Project directory exists** and you're in it
- [ ] **Wallet is initialized** with Testnet Conway faucet

## ✅ Build Checks

- [ ] **Project compiles** (`cargo build --release --target wasm32-unknown-unknown`)
- [ ] **No compilation errors** (check output for errors)
- [ ] **WASM files exist**:
  - [ ] `target/wasm32-unknown-unknown/release/gm_contract.wasm`
  - [ ] `target/wasm32-unknown-unknown/release/gm_service.wasm`

## ✅ Deployment Checks

- [ ] **Wallet initialized** for Testnet Conway (`linera wallet init --faucet https://faucet.testnet-conway.linera.net`)
- [ ] **Chain requested** from Testnet Conway (`linera wallet request-chain --faucet https://faucet.testnet-conway.linera.net`)
- [ ] **Chain ID saved** (from `linera wallet show`)
- [ ] **Owner ID saved** (from `linera wallet show`)
- [ ] **Modules published** to Testnet Conway (`linera publish-module ...`)
- [ ] **Module ID saved**
- [ ] **Application created** on Testnet Conway (`linera create-application ...`)
- [ ] **Application ID saved**
- [ ] **Application verified** (`linera query-application <APP_ID> <CHAIN_ID>` returns data)

## ✅ Service Checks

- [ ] **Environment variables set**:
  - [ ] `LINERA_WALLET`
  - [ ] `LINERA_KEYSTORE`
  - [ ] `LINERA_STORAGE`
- [ ] **Service starts** (`linera service --port 8080`)
- [ ] **Service connects** to Testnet Conway (check logs)
- [ ] **GraphQL endpoint accessible** (`curl http://localhost:8080/chains/<CHAIN_ID>/applications/<APP_ID>`)

## ✅ Frontend Checks

- [ ] **Dependencies installed** (`npm install` in `web-frontend`)
- [ ] **.env file created** with correct values:
  - [ ] `VITE_CHAIN_ID`
  - [ ] `VITE_APP_ID`
  - [ ] `VITE_OWNER_ID`
  - [ ] `VITE_PORT=8080`
  - [ ] `VITE_HOST=localhost`
- [ ] **Frontend builds** (`npm run build`)
- [ ] **Frontend runs** (`npm run dev`)
- [ ] **Application loads** in browser
- [ ] **No console errors** (check browser DevTools)
- [ ] **GraphQL queries work** (test functionality)

## ✅ Connection to Testnet Conway

- [ ] **Wallet uses Testnet Conway faucet** (check with `linera wallet show`)
- [ ] **Service connects to Testnet Conway** (not local network)
- [ ] **Application deployed on Testnet Conway** (not local network)
- [ ] **Can query application** on Testnet Conway

## ✅ Submission Requirements

- [ ] **Project compiles** ✓
- [ ] **Includes functional Linera contract** ✓
- [ ] **Connects to Testnet Conway** ✓
- [ ] **Public GitHub repo** with README
- [ ] **Live demo link** (or instructions for local demo)
- [ ] **Team member info** (Discord, Wallet Address)
- [ ] **Changelog** (for wave submission)

## 🚨 Common Issues

If any check fails:

1. **Doesn't compile**: See `TESTNET_CONWAY_DEPLOYMENT.md` troubleshooting section
2. **Doesn't connect to Testnet Conway**: Verify faucet URL is `https://faucet.testnet-conway.linera.net`
3. **Service doesn't start**: Check environment variables are set correctly
4. **Frontend can't connect**: Verify service is running and URLs are correct

## 📝 Quick Commands

```bash
# Build
cargo build --release --target wasm32-unknown-unknown

# Publish
linera publish-module target/wasm32-unknown-unknown/release/gm_{contract,service}.wasm

# Create App
linera create-application <MODULE_ID> <CHAIN_ID> --json-argument '{}'

# Query
linera query-application <APP_ID> <CHAIN_ID>

# Run Service
linera service --port 8080

# Show Wallet
linera wallet show
```

## 🎯 Final Verification

Before submitting:

1. **Build project**: Should compile without errors
2. **Deploy to Testnet Conway**: Application should be on testnet
3. **Run service**: Service should connect to Testnet Conway
4. **Test application**: All features should work
5. **Document deployment**: README should include deployment steps

---

**If all checks pass, you're ready to submit! 🚀**
