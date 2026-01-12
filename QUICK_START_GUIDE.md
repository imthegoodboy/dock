# Quick Start Guide: Building Linera Apps for Wavehack

## TL;DR - What You Need to Know

### What is GMIC?
GMIC is a **decentralized social messaging app** on Linera that demonstrates:
- Real-time messaging (text, GIF, voice)
- User profiles on-chain
- Leaderboards & social features
- GraphQL API with subscriptions
- Cross-chain communication

### Project Structure (GMIC Reference)

```
gmic-buildathon/
├── src/                          # Rust smart contract
│   ├── lib.rs                    # Types, ABI, Operations
│   ├── contract.rs               # Business logic (WASM)
│   ├── service.rs                # GraphQL API
│   └── state.rs                  # On-chain state (Views)
├── web-frontend/                 # React frontend
│   ├── src/
│   │   ├── App.js                # Main component
│   │   ├── providers/            # GraphQL, Wallet
│   │   ├── services/             # GraphQL operations
│   │   └── components/           # UI components
│   └── package.json
├── Cargo.toml                    # Rust dependencies
└── README.md
```

---

## How GMIC Works (Simple Flow)

```
1. User sends message (Frontend)
   ↓
2. GraphQL mutation → Linera Service
   ↓
3. Service schedules operation → Contract
   ↓
4. Contract validates & updates state
   ↓
5. Event emitted → Stream
   ↓
6. Subscription → Frontend updates
```

---

## Building Your Own Project (5 Steps)

### Step 1: Setup Environment

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install WASM target
rustup target add wasm32-unknown-unknown

# Install Linera SDK
cargo install --locked linera-service@0.15.7 linera-storage-service@0.15.7

# Setup wallet
export LINERA_WALLET="$HOME/.config/wallet.json"
linera wallet init --faucet https://faucet.testnet-conway.linera.net
```

### Step 2: Create Project Structure

```bash
# Clone linera-protocol (if needed)
git clone https://github.com/linera-io/linera-protocol
cd linera-protocol/examples

# Create your app (or add to workspace)
mkdir my-app
cd my-app
cargo init --name my_app

# Create source files
touch src/lib.rs src/contract.rs src/service.rs src/state.rs
```

### Step 3: Write Core Files

**Cargo.toml** - Add dependencies:
```toml
[dependencies]
linera-sdk.workspace = true
async-graphql.workspace = true
serde.workspace = true
```

**src/lib.rs** - Define types:
```rust
#[derive(Clone, Serialize, Deserialize, Debug)]
pub enum MyOperation {
    DoSomething { param: String },
}
```

**src/state.rs** - State management:
```rust
#[derive(RootView)]
pub struct MyState {
    pub data: MapView<AccountOwner, String>,
}
```

**src/contract.rs** - Business logic:
```rust
async fn execute_operation(&mut self, op: MyOperation) {
    match op {
        MyOperation::DoSomething { param } => {
            // Update state
        }
    }
}
```

**src/service.rs** - GraphQL API:
```rust
async fn handle_query(&self, request: Request) -> Response {
    // GraphQL schema
}
```

### Step 4: Build & Deploy

```bash
# Build WASM
cargo build --release --target wasm32-unknown-unknown

# Publish modules
linera publish-module target/wasm32-unknown-unknown/release/my_app_{contract,service}.wasm

# Create application
linera create-application <MODULE_ID> <CHAIN_ID>
```

### Step 5: Run Service

```bash
# Start Linera service
linera service --port 8080

# Access GraphQL at:
# http://localhost:8080/chains/<CHAIN_ID>/applications/<APP_ID>
```

---

## Key Concepts

### 1. Views (State Storage)
- **MapView**: Key-value pairs `MapView<Key, Value>`
- **RegisterView**: Single value `RegisterView<Value>`

### 2. Operations vs Messages
- **Operations**: Execute on current chain
- **Messages**: Cross-chain communication

### 3. GraphQL API
- **Queries**: Read data
- **Mutations**: Schedule operations
- **Subscriptions**: Real-time updates

### 4. Contract Lifecycle
```
instantiate() → execute_operation() → execute_message() → store()
```

---

## Common Patterns

### Pattern 1: State Update
```rust
async fn update_state(&mut self) -> Result<(), ViewError> {
    self.data.insert(&key, value)?;
    self.save().await?;
    Ok(())
}
```

### Pattern 2: Operation Handling
```rust
async fn execute_operation(&mut self, op: MyOperation) {
    match op {
        MyOperation::Action { param } => {
            // Validate
            // Update state
            // Emit event
        }
    }
}
```

### Pattern 3: GraphQL Query
```rust
async fn get_data(&self, owner: AccountOwner) -> Result<Option<Data>, Error> {
    let state = self.state.lock().await;
    Ok(state.data.get(&owner).await?)
}
```

### Pattern 4: GraphQL Mutation
```rust
async fn create_data(&self, owner: AccountOwner, data: Data) -> Result<Response, Error> {
    let op = MyOperation::CreateData { owner, data };
    self.runtime.schedule_operation(&op);
    Ok(Response { success: true })
}
```

---

## Project Ideas for Wavehack

### 1. Prediction Markets
- Real-time betting on events
- Odds calculation
- Resolution mechanisms

### 2. Games
- Turn-based games (chess, cards)
- Multiplayer games
- AI NPCs

### 3. Market Infrastructure
- Oracle services
- Analytics dashboards
- Trading tools

---

## Submission Checklist

- [ ] Compiles and runs
- [ ] Functional Linera contract
- [ ] Public GitHub repo
- [ ] Live demo (one of):
  - Linera Web client
  - CheCko Wallet
  - Croissant
  - Docker template
- [ ] README with setup instructions
- [ ] Team info (Discord, Wallet)
- [ ] Changelog (for wave submissions)

---

## Quick Commands Reference

```bash
# Wallet setup
linera wallet init --faucet https://faucet.testnet-conway.linera.net
linera wallet request-chain --faucet https://faucet.testnet-conway.linera.net
linera wallet show

# Build
cargo build --release --target wasm32-unknown-unknown

# Publish
linera publish-module target/wasm32-unknown-unknown/release/app_{contract,service}.wasm

# Create app
linera create-application <MODULE_ID> <CHAIN_ID>

# Run service
linera service --port 8080
```

---

## Resources

- **Docs**: https://linera.io/docs
- **GitHub**: https://github.com/linera-io/linera-protocol
- **Discord**: Join for support
- **GMIC Code**: Use as reference implementation

---

## Tips

1. **Start simple** - Core features first
2. **Use GMIC** - Study the code patterns
3. **Test locally** - Use local network
4. **Iterate** - Submit each wave with improvements
5. **Document** - Clear README helps judges

---

**For detailed guide, see: LINERA_WAVEHACK_GUIDE.md**
