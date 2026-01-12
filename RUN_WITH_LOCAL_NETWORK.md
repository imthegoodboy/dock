# Complete Guide: Running Snapmessage with Local Linera Network

## 🎯 What You Just Did

You started a **local Linera test network**! This is perfect for development because:
- ✅ Runs on your computer (no internet needed)
- ✅ Fast transactions
- ✅ Free test tokens
- ✅ Complete control

**Your network is now running!** Keep that terminal open (the one showing "READY!").

---

## 📋 Complete Step-by-Step Guide

### Step 1: Set Up Wallet for Local Network

The network output shows you need to set environment variables. In a **NEW terminal** (keep the network running!):

```bash
# Copy these EXACTLY as shown in your network output
export LINERA_WALLET="/tmp/.tmpdZXE8B/wallet_0.json"
export LINERA_KEYSTORE="/tmp/.tmpdZXE8B/keystore_0.json"
export LINERA_STORAGE="rocksdb:/tmp/.tmpdZXE8B/client_0.db"

# Verify the wallet exists
linera wallet show
```

**Note:** The path `/tmp/.tmpdZXE8B/` is temporary and will change each time you restart the network. Always copy the exact paths from the network output.

### Step 2: Get Your Chain ID and Owner ID

```bash
# Show wallet information (save these values!)
linera wallet show
```

You'll see output like:
```
Wallet: /tmp/.tmpdZXE8B/wallet_0.json

Chain: e476187f6ddfeb9d588c7b45d3df334d5501d6499b3f9ad5595cae86cce16a650
Owner: a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6q7r8s9t0
```

**SAVE THESE VALUES!** You'll need them later:
- **Chain ID**: `ff927d7899fad4ac0285e16d89cfbc36aa755f2ae1a276d6c776698f007a7407`
- **Owner ID**: `a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6q7r8s9t0`
0x15231139171fa031a99fa88de9e90ccdd67ca3ab4dc0d7048512d54aacfb7eb5

### Step 3: Navigate to Your Project

```bash
# Navigate to your project
cd /mnt/c/Users/parth/Desktop/gmic-buildathon

# OR if you copied it to WSL home
cd ~/gmic-buildathon
```

### Step 4: Build Your Contract

```bash
# Build the contract for WebAssembly
cargo build --release --target wasm32-unknown-unknown
```

**This will take 2-5 minutes.** When done, you should see:
```
Finished release [optimized] target(s) in 2m 30s
```

Check that the WASM files were created:
```bash
ls -lh target/wasm32-unknown-unknown/release/gm_*.wasm
```

You should see:
- `gm_contract.wasm`
- `gm_service.wasm`

### Step 5: Publish Your Module

```bash
# Publish both contract and service modules
# Make sure you're using the linera command from the local network build
# If you're in linera-protocol directory, use: ./target/debug/linera
# Or if installed globally, just: linera

MODULE_ID=$(linera publish-module \
    target/wasm32-unknown-unknown/release/gm_contract.wasm \
    target/wasm32-unknown-unknown/release/gm_service.wasm)

# Save and display the Module ID
echo "Module ID: $MODULE_ID"
echo $MODULE_ID > module_id.txt
```

**Save the Module ID!** It looks like: `f1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2b3`

### Step 6: Create Your Application

```bash
# Replace <CHAIN_ID> with your actual Chain ID from Step 2
# Example:
APP_ID=$(linera create-application "$MODULE_ID" "e476187f6ddfeb9d588c7b45d3df334d5501d6499b3f9ad5595cae86cce16a650" --json-argument '{}')

# Or use the saved Chain ID
CHAIN_ID=$(linera wallet show | grep -E "^Chain:" | awk '{print $2}' | head -1)
APP_ID=$(linera create-application "$MODULE_ID" "$CHAIN_ID" --json-argument '{}')

# Save and display the Application ID
echo "Application ID: $APP_ID"
echo $APP_ID > app_id.txt
```

**Save the Application ID!** It looks like: `x1y2z3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5`

### Step 7: Start GraphQL Service

In the **same terminal** (where you set the wallet variables):

```bash
# Start the GraphQL service (different from the network!)
# Use port 8080 for your app
linera service --port 8080
```

**Keep this terminal open!** This service provides the API for your frontend.

**Note:** If you're using the local network build:
```bash
# If you're in linera-protocol directory
./target/debug/linera service --port 8080

# Or if linera is in PATH
linera service --port 8080
```

### Step 8: Start Frontend

Open a **THIRD terminal**:

```bash
# Navigate to frontend directory
cd /mnt/c/Users/parth/Desktop/gmic-buildathon/web-frontend

# Install dependencies (first time only)
npm install

# Start development server
npm run dev
```

This will start on `http://localhost:3000`

### Step 9: Access Your Application

Open your browser and go to:

```
http://localhost:3000/<CHAIN_ID>?app=<APP_ID>&owner=<OWNER_ID>&port=8080
```

**Replace with your actual values:**
- `<CHAIN_ID>` - From Step 2
- `<APP_ID>` - From Step 6
- `<OWNER_ID>` - From Step 2

**Example:**
```
http://localhost:3000/e476187f6ddfeb9d588c7b45d3df334d5501d6499b3f9ad5595cae86cce16a650?app=x1y2z3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5&owner=a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6q7r8s9t0&port=8080
```

---

## ✅ How to Verify Everything is On-Chain

### Method 1: Check Wallet Status

```bash
# In terminal where wallet is set
linera wallet show

# Look for your Application ID in the output
# If it's listed, your app is on-chain!
```

### Method 2: Query Application State

```bash
# Query your application
linera query-application <APP_ID> <CHAIN_ID>

# Example:
# linera query-application x1y2z3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5 e476187f6ddfeb9d588c7b45d3df334d5501d6499b3f9ad5595cae86cce16a650

# If it returns data (even if empty), your app is on-chain!
```

### Method 3: Check Service Logs

In the terminal running `linera service` (Step 7), look for:
```
Application <APP_ID> loaded
Query received for application <APP_ID>
```

These logs confirm your app is running and on-chain!

### Method 4: Test GraphQL API Directly

```bash
# Test the GraphQL endpoint
curl -X POST http://localhost:8080 \
  -H "Content-Type: application/json" \
  -d '{
    "query": "{ messages { content timestamp } }"
  }'

# If you get a response (even if empty array), your app is on-chain!
```

### Method 5: Check Frontend Connection

1. Open browser DevTools (F12)
2. Go to **Network** tab
3. Look for requests to `localhost:8080`
4. If you see successful GraphQL requests, your app is connected and on-chain!

### Method 6: Check Network Status

In the terminal running `linera net up` (your first terminal):
- Should show "READY!"
- No errors
- Network is running

---

## 🔧 Complete Setup Script

Here's a complete script you can use (save as `setup.sh`):

```bash
#!/bin/bash
set -e

echo "=== Snapmessage Setup Script ==="

# Step 1: Get wallet paths from network output (USER MUST SET THESE)
if [ -z "$LINERA_WALLET" ]; then
    echo "ERROR: Please set LINERA_WALLET, LINERA_KEYSTORE, LINERA_STORAGE first!"
    echo "Copy the export commands from 'linera net up' output"
    exit 1
fi

# Step 2: Show wallet info
echo "Step 2: Checking wallet..."
linera wallet show

# Step 3: Build contract
echo "Step 3: Building contract..."
cd /mnt/c/Users/parth/Desktop/gmic-buildathon
cargo build --release --target wasm32-unknown-unknown

# Step 4: Publish module
echo "Step 4: Publishing module..."
MODULE_ID=$(linera publish-module \
    target/wasm32-unknown-unknown/release/gm_contract.wasm \
    target/wasm32-unknown-unknown/release/gm_service.wasm)
echo "Module ID: $MODULE_ID"
echo $MODULE_ID > module_id.txt

# Step 5: Get Chain ID and create application
echo "Step 5: Creating application..."
CHAIN_ID=$(linera wallet show | grep -E "^Chain:" | awk '{print $2}' | head -1)
echo "Chain ID: $CHAIN_ID"

APP_ID=$(linera create-application "$MODULE_ID" "$CHAIN_ID" --json-argument '{}')
echo "Application ID: $APP_ID"
echo $APP_ID > app_id.txt

# Step 6: Get Owner ID
OWNER_ID=$(linera wallet show | grep -E "^Owner:" | awk '{print $2}' | head -1)
echo "Owner ID: $OWNER_ID"

# Step 7: Display access URL
echo ""
echo "=== Setup Complete! ==="
echo "Module ID: $MODULE_ID"
echo "Application ID: $APP_ID"
echo "Chain ID: $CHAIN_ID"
echo "Owner ID: $OWNER_ID"
echo ""
echo "Access URL:"
echo "http://localhost:3000/$CHAIN_ID?app=$APP_ID&owner=$OWNER_ID&port=8080"
echo ""
echo "Next steps:"
echo "1. Terminal 1: Keep 'linera net up' running"
echo "2. Terminal 2: Run 'linera service --port 8080'"
echo "3. Terminal 3: Run 'cd web-frontend && npm run dev'"
echo "4. Open the URL above in your browser"
```

---

## 🐛 Common Errors & Solutions

### Error: "Chain not found"

**Cause:** Wrong Chain ID or network not running

**Solution:**
```bash
# Make sure network is running (Terminal 1)
# Check wallet
linera wallet show

# Use the EXACT Chain ID from output
# Make sure you're using the same terminal/session where wallet is set
```

### Error: "Module not found" or "WASM file not found"

**Cause:** Build didn't complete or wrong path

**Solution:**
```bash
# Check if files exist
ls -lh target/wasm32-unknown-unknown/release/gm_*.wasm

# If not, rebuild
cargo build --release --target wasm32-unknown-unknown

# Make sure you're in the project directory
pwd  # Should show: .../gmic-buildathon
```

### Error: "Connection refused" on port 8080

**Cause:** Service not running or wrong port

**Solution:**
```bash
# Make sure 'linera service --port 8080' is running in Terminal 2
# Check if port is in use
netstat -tulpn | grep 8080

# Try different port
linera service --port 8081
# Then update URL: ...&port=8081
```

### Error: "Wallet not found" or "Permission denied"

**Cause:** Wrong wallet path or network restarted

**Solution:**
```bash
# If you restarted the network, copy NEW paths from 'linera net up' output
# Set environment variables again
export LINERA_WALLET="/tmp/.tmpdZXE8B/wallet_0.json"  # Use NEW path
export LINERA_KEYSTORE="/tmp/.tmpdZXE8B/keystore_0.json"
export LINERA_STORAGE="rocksdb:/tmp/.tmpdZXE8B/client_0.db"

# Verify
linera wallet show
```

### Error: "Application not found" when accessing frontend

**Cause:** Wrong Application ID or Chain ID in URL

**Solution:**
```bash
# Get correct IDs
linera wallet show

# Check saved IDs
cat app_id.txt
cat module_id.txt

# Verify application exists
linera query-application <APP_ID> <CHAIN_ID>
```

### Error: Frontend shows "Failed to fetch" or "Network error"

**Cause:** Service not running or wrong URL

**Solution:**
1. Make sure `linera service --port 8080` is running (Terminal 2)
2. Check URL format (must include chain, app, owner, port)
3. Check browser console (F12) for detailed errors
4. Test GraphQL endpoint directly: `curl http://localhost:8080`

---

## 📊 Summary: What Each Terminal Does

### Terminal 1: Network
```bash
cd ~/linera-protocol
./target/debug/linera net up
```
**Purpose:** Runs the local blockchain network  
**Status:** Must stay running (shows "READY!")

### Terminal 2: Wallet & Service
```bash
# Set wallet (from network output)
export LINERA_WALLET="/tmp/.tmpdZXE8B/wallet_0.json"
export LINERA_KEYSTORE="/tmp/.tmpdZXE8B/keystore_0.json"
export LINERA_STORAGE="rocksdb:/tmp/.tmpdZXE8B/client_0.db"

# Build, publish, create app (one-time)
cargo build --release --target wasm32-unknown-unknown
linera publish-module ...
linera create-application ...

# Run service (keep running)
linera service --port 8080
```
**Purpose:** Wallet operations, building, publishing, and GraphQL API  
**Status:** Service must stay running

### Terminal 3: Frontend
```bash
cd web-frontend
npm install  # First time only
npm run dev
```
**Purpose:** React frontend development server  
**Status:** Must stay running

---

## 🎯 Quick Verification Checklist

Before accessing your app, verify:

- [ ] Terminal 1: Network shows "READY!"
- [ ] Terminal 2: Wallet variables set, service running on port 8080
- [ ] Terminal 2: Contract built (WASM files exist)
- [ ] Terminal 2: Module published (have Module ID)
- [ ] Terminal 2: Application created (have Application ID)
- [ ] Terminal 3: Frontend running on port 3000
- [ ] Browser: URL has correct Chain ID, App ID, Owner ID, port
- [ ] Browser DevTools: No console errors, network requests to 8080 succeed

---

## 🔄 Restarting Everything

If you need to restart:

1. **Stop everything:**
   - Terminal 1: Press Ctrl+C (stops network)
   - Terminal 2: Press Ctrl+C (stops service)
   - Terminal 3: Press Ctrl+C (stops frontend)

2. **Restart network:**
   ```bash
   cd ~/linera-protocol
   ./target/debug/linera net up
   # Copy NEW wallet paths from output
   ```

3. **Set wallet in new terminal:**
   ```bash
   # Use NEW paths from network output
   export LINERA_WALLET="/tmp/.tmpdZXE8B/wallet_0.json"
   export LINERA_KEYSTORE="/tmp/.tmpdZXE8B/keystore_0.json"
   export LINERA_STORAGE="rocksdb:/tmp/.tmpdZXE8B/client_0.db"
   ```

4. **Rebuild and republish** (network restarted = new chain):
   ```bash
   cargo build --release --target wasm32-unknown-unknown
   MODULE_ID=$(linera publish-module ...)
   APP_ID=$(linera create-application ...)
   ```

5. **Start service and frontend again**

---

## 💡 Tips

1. **Keep all terminals open** - Each service needs to keep running
2. **Save your IDs** - Chain ID, Owner ID, Module ID, App ID change when network restarts
3. **Check logs** - Terminal outputs show what's happening
4. **Test GraphQL** - Use curl to test API directly
5. **Browser DevTools** - Check console and network tabs for errors

---

**You're all set!** Follow these steps and your Snapmessage app will be running on the local Linera network! 🚀
