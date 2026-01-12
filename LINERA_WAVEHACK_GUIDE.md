# Complete Guide:  Building Your Own Linera Project
 
  
## Building Your Own Linera Project

### Project Categories for Wavehack

Based on the Wavehack requirements, you can build:

1. **Prediction Markets**
   - Real-time betting on events
   - Odds calculation
   - Resolution mechanisms
   - Example: Sports betting, event outcome markets

2. **Games**
   - Turn-based games (chess, cards)
   - Real-time multiplayer games
   - AI-powered NPCs
   - Example: On-chain chess, card games, strategy games

3. **Market Infrastructure**
   - Oracle services
   - Analytics dashboards
   - Trading tools
   - Example: Real-time market data feeds, trading bots

### Choosing Your Project Type

Consider:
- **Real-time requirements**: Does it need instant updates?
- **User interactions**: Multiple users interacting simultaneously?
- **Data flow**: High-frequency data updates?
- **Cross-chain needs**: Communication between chains?

---

## Setup Requirements & Installation

### Prerequisites

1. **Rust** (Latest stable version)
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Node.js** (v16 or higher)
   ```bash
   # Using nvm (recommended)
   curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.39.0/install.sh | bash
   nvm install 18
   ```

3. **Linera SDK** (v0.15.7)
   ```bash
   cargo install --locked linera-service@0.15.7 linera-storage-service@0.15.7
   ```

4. **WASM Target** (for Rust compilation)
   ```bash
   rustup target add wasm32-unknown-unknown
   ```

5. **Additional Tools** (Optional)
   - Docker (for containerized deployment)
   - Git (for version control)

### Environment Setup

1. **Clone Linera Protocol Repository**
   ```bash
   git clone https://github.com/linera-io/linera-protocol
   cd linera-protocol
   ```

2. **Set Up Wallet**
   ```bash
   export LINERA_WALLET="$HOME/.config/wallet.json"
   export LINERA_KEYSTORE="$HOME/.config/keystore.json"
   export LINERA_STORAGE="rocksdb:$HOME/.config/wallet.db"
   
   linera wallet init --faucet https://faucet.testnet-conway.linera.net
   ```

3. **Request Test Chain**
   ```bash
   linera wallet request-chain --faucet https://faucet.testnet-conway.linera.net
   ```

---

## Step-by-Step Project Creation

### Step 1: Create Project Structure

```bash
# Create your project directory
mkdir my-linera-app
cd my-linera-app

# Initialize Rust project
cargo init --name my_app

# Create source structure
mkdir -p src
mkdir -p web-frontend/src/{components,providers,services,utils,pages}
```

### Step 2: Configure Cargo.toml

Create/edit `Cargo.toml`:

```toml
[package]
name = "my_app"
version = "0.1.0"
edition = "2021"

[features]
test = []

[dependencies]
async-graphql.workspace = true
futures.workspace = true
linera-sdk.workspace = true
serde_json.workspace = true
serde.workspace = true
log.workspace = true
tokio = { version = "1.36.0", default-features = false, features = ["rt", "sync"] }

[[bin]]
name = "my_app_contract"
path = "src/contract.rs"

[[bin]]
name = "my_app_service"
path = "src/service.rs"
```

**Important**: Your project must be added to `linera-protocol/examples/Cargo.toml` workspace.

### Step 3: Define Types (lib.rs)

Create `src/lib.rs`:

```rust
#![cfg_attr(target_arch = "wasm32", no_main)]

use serde::{Deserialize, Serialize};
use linera_sdk::linera_base_types::AccountOwner;
use linera_sdk::abi::{ContractAbi, ServiceAbi};
use async_graphql::{InputObject, SimpleObject};

// Define your data structures
#[derive(Clone, Serialize, Deserialize, Debug, SimpleObject, InputObject)]
#[graphql(input_name = "MyDataInput")]
pub struct MyData {
    pub field1: String,
    pub field2: u64,
}

// Define operations
#[derive(Clone, Serialize, Deserialize, Debug)]
pub enum MyOperation {
    CreateData { owner: AccountOwner, data: MyData },
    UpdateData { owner: AccountOwner, data: MyData },
}

// Define messages (for cross-chain)
#[derive(Clone, Serialize, Deserialize, Debug)]
pub enum MyMessage {
    DataCreated { owner: AccountOwner, data: MyData },
}

// Define ABI
pub struct MyAbi;

impl ContractAbi for MyAbi {
    type Operation = MyOperation;
    type Response = ();
}

impl ServiceAbi for MyAbi {
    type Query = async_graphql::Request;
    type QueryResponse = async_graphql::Response;
}
```

### Step 4: Create State Management (state.rs)

Create `src/state.rs`:

```rust
use linera_sdk::views::{MapView, RegisterView, RootView, ViewError};
use linera_sdk::ViewStorageContext;
use linera_sdk::linera_base_types::{AccountOwner, ChainId};
use my_app::MyData;

#[derive(RootView)]
#[view(context = ViewStorageContext)]
pub struct MyState {
    pub owner: RegisterView<Option<AccountOwner>>,
    pub data_store: MapView<AccountOwner, MyData>,
    pub total_count: RegisterView<u64>,
}

impl MyState {
    pub fn create_empty(context: ViewStorageContext) -> Self {
        Self {
            owner: RegisterView::new(context.clone()).expect("Failed to create owner"),
            data_store: MapView::new(context.clone()).expect("Failed to create data_store"),
            total_count: RegisterView::new(context.clone()).expect("Failed to create total_count"),
        }
    }

    pub async fn load(context: ViewStorageContext) -> Result<Self, ViewError> {
        let owner_context = context.clone_with_base_key(b"my_owner".to_vec());
        let data_context = context.clone_with_base_key(b"my_data".to_vec());
        let count_context = context.clone_with_base_key(b"my_count".to_vec());
        
        Ok(Self {
            owner: RegisterView::load(owner_context).await?,
            data_store: MapView::load(data_context).await?,
            total_count: RegisterView::load(count_context).await?,
        })
    }

    pub async fn set_owner(&mut self, owner: AccountOwner) -> Result<(), ViewError> {
        self.owner.set(Some(owner));
        Ok(())
    }

    pub async fn save(&mut self) -> Result<(), ViewError> {
        self.owner.save();
        self.data_store.save();
        self.total_count.save();
        Ok(())
    }
}
```

### Step 5: Implement Contract (contract.rs)

Create `src/contract.rs`:

```rust
#![cfg_attr(target_arch = "wasm32", no_main)]

mod state;
use crate::state::MyState;
use linera_sdk::{Contract, ContractRuntime};
use linera_sdk::abi::WithContractAbi;
use linera_sdk::views::RootView;
use std::sync::Arc;
use tokio::sync::Mutex;
use my_app::{MyAbi, MyMessage, MyOperation, MyData};

linera_sdk::contract!(MyContract);

pub struct MyContract {
    state: Arc<Mutex<MyState>>,
    runtime: ContractRuntime<Self>,
}

impl Contract for MyContract {
    type Message = MyMessage;
    type Parameters = ();
    type InstantiationArgument = serde_json::Value;
    type EventValue = MyMessage;

    async fn load(runtime: ContractRuntime<Self>) -> Self {
        let context = runtime.root_view_storage_context();
        let state = match MyState::load(context.clone()).await {
            Ok(state) => state,
            Err(_) => MyState::create_empty(context),
        };
        Self {
            state: Arc::new(Mutex::new(state)),
            runtime,
        }
    }

    async fn instantiate(&mut self, _argument: Self::InstantiationArgument) {
        let mut state = self.state.lock().await;
        if state.owner.get().is_none() {
            let contract_address: AccountOwner = self.runtime.application_id().into();
            let _ = state.set_owner(contract_address).await;
            log::info!("Contract initialized with owner: {}", contract_address);
        }
    }

    async fn execute_operation(&mut self, operation: MyOperation) {
        let mut state = self.state.lock().await;
        let timestamp = self.runtime.system_time();
        
        match operation {
            MyOperation::CreateData { owner, data } => {
                // Validate and store data
                state.data_store.insert(&owner, data.clone())?;
                
                // Update counter
                let count = *state.total_count.get();
                state.total_count.set(count + 1);
                
                // Emit event
                let event = MyMessage::DataCreated {
                    owner: owner.clone(),
                    data: data.clone(),
                };
                self.runtime.emit(
                    linera_sdk::linera_base_types::StreamName::from("data_events"),
                    &event,
                );
                
                log::info!("Data created for owner: {}", owner);
            }
            MyOperation::UpdateData { owner, data } => {
                // Update existing data
                state.data_store.insert(&owner, data.clone())?;
                log::info!("Data updated for owner: {}", owner);
            }
        }
        
        let _ = state.save().await;
    }

    async fn execute_message(&mut self, message: Self::Message) {
        // Handle cross-chain messages
        match message {
            MyMessage::DataCreated { owner, data } => {
                let mut state = self.state.lock().await;
                state.data_store.insert(&owner, data)?;
                let _ = state.save().await;
            }
        }
    }

    async fn store(self) {
        let mut state = self.state.lock().await;
        let _ = state.save().await;
    }
}

impl WithContractAbi for MyContract {
    type Abi = MyAbi;
}
```

### Step 6: Implement Service (service.rs)

Create `src/service.rs`:

```rust
#![cfg_attr(target_arch = "wasm32", no_main)]

mod state;
use self::state::MyState;
use my_app::{MyAbi, MyOperation, MyData};
use async_graphql::{Object, Request, Response, Schema, SimpleObject};
use linera_sdk::{Service, ServiceRuntime};
use linera_sdk::abi::WithServiceAbi;
use linera_sdk::linera_base_types::AccountOwner;
use std::sync::Arc;
use tokio::sync::Mutex;

linera_sdk::service!(MyService);

impl WithServiceAbi for MyService {
    type Abi = MyAbi;
}

pub struct MyService {
    state: Arc<Mutex<MyState>>,
    runtime: Arc<ServiceRuntime<Self>>,
}

impl Service for MyService {
    type Parameters = ();

    async fn new(runtime: ServiceRuntime<Self>) -> Self {
        let context = runtime.root_view_storage_context();
        let state = match MyState::load(context.clone()).await {
            Ok(state) => state,
            Err(_) => MyState::create_empty(context),
        };
        Self {
            state: Arc::new(Mutex::new(state)),
            runtime: Arc::new(runtime),
        }
    }

    async fn handle_query(&self, request: Request) -> Response {
        let schema = Schema::build(
            QueryRoot {
                state: Arc::clone(&self.state),
                runtime: Arc::clone(&self.runtime),
            },
            MutationRoot {
                runtime: Arc::clone(&self.runtime),
                state: Arc::clone(&self.state),
            },
            EmptySubscription,
        )
        .finish();
        schema.execute(request).await
    }
}

#[derive(SimpleObject)]
struct MyDataResponse {
    owner: String,
    data: MyData,
}

#[derive(SimpleObject)]
struct CreateDataResponse {
    success: bool,
    message: String,
}

struct QueryRoot {
    state: Arc<Mutex<MyState>>,
    runtime: Arc<ServiceRuntime<MyService>>,
}

struct MutationRoot {
    runtime: Arc<ServiceRuntime<MyService>>,
    state: Arc<Mutex<MyState>>,
}

struct EmptySubscription;

#[Object]
impl QueryRoot {
    async fn get_data(
        &self,
        _ctx: &async_graphql::Context<'_>,
        owner: AccountOwner,
    ) -> Result<Option<MyDataResponse>, async_graphql::Error> {
        let state = self.state.lock().await;
        if let Some(data) = state.data_store.get(&owner).await? {
            Ok(Some(MyDataResponse {
                owner: owner.to_string(),
                data,
            }))
        } else {
            Ok(None)
        }
    }

    async fn get_total_count(&self, _ctx: &async_graphql::Context<'_>) -> Result<u64, async_graphql::Error> {
        let state = self.state.lock().await;
        Ok(*state.total_count.get())
    }
}

#[Object]
impl MutationRoot {
    async fn create_data(
        &self,
        _ctx: &async_graphql::Context<'_>,
        owner: AccountOwner,
        data: MyData,
    ) -> Result<CreateDataResponse, async_graphql::Error> {
        let operation = MyOperation::CreateData {
            owner: owner.clone(),
            data: data.clone(),
        };
        
        self.runtime.schedule_operation(&operation);
        
        Ok(CreateDataResponse {
            success: true,
            message: format!("Data creation scheduled for owner: {}", owner),
        })
    }
}
```

### Step 7: Build and Publish

```bash
# Build WASM modules
cd /path/to/linera-protocol/examples
cargo build --release --target wasm32-unknown-unknown

# Publish modules
linera publish-module \
    examples/target/wasm32-unknown-unknown/release/my_app_{contract,service}.wasm

# Create application
linera create-application <MODULE_ID> <CHAIN_ID>
```

### Step 8: Start Linera Service

```bash
linera service --port 8080
```

### Step 9: Create Frontend (Optional)

See GMIC's frontend structure as reference:
- React + Vite
- Apollo Client for GraphQL
- Wallet integration (Dynamic Labs or Linera client)
- Tailwind CSS for styling

---

## How Everything Works Together

### Complete Application Flow

```
1. DEVELOPMENT
   ├─> Write Rust code (contract, service, state)
   ├─> Compile to WASM
   └─> Test locally

2. DEPLOYMENT
   ├─> Publish WASM modules to Linera
   ├─> Create application instance
   └─> Get Application ID

3. RUNTIME
   ├─> Linera Service runs (GraphQL API)
   ├─> Contract executes operations
   └─> State stored on-chain

4. FRONTEND
   ├─> Connect to GraphQL endpoint
   ├─> Query data
   ├─> Send mutations
   └─> Subscribe to updates
```

### Request Flow

```
User Action
    ↓
Frontend (React)
    ↓ (GraphQL Query/Mutation)
Apollo Client
    ↓ (HTTP/WebSocket)
Linera Service (service.rs)
    ↓ (Schedule Operation)
Contract (contract.rs)
    ↓ (Update State)
Views (state.rs)
    ↓ (Persist)
Blockchain Storage
    ↓ (Emit Event)
Event Stream
    ↓ (Subscription)
Frontend Update
```

### Key Integration Points

1. **Wallet Connection**
   - User connects wallet (Dynamic Labs or Linera client)
   - Frontend gets user's AccountOwner address
   - Address used for all operations

2. **GraphQL Endpoint**
   - URL: `http://localhost:8080/chains/{CHAIN_ID}/applications/{APP_ID}`
   - Supports queries, mutations, subscriptions
   - WebSocket for real-time updates

3. **Operation Execution**
   - Mutations schedule operations
   - Operations executed asynchronously
   - Results available via queries

4. **Real-time Updates**
   - Subscriptions listen to event streams
   - Events emitted from contract
   - Frontend automatically updates

---

## Common Patterns & Best Practices

### 1. State Management Pattern

```rust
// Always use Views for state
pub struct MyState {
    // Single values: RegisterView
    pub counter: RegisterView<u64>,
    
    // Key-value pairs: MapView
    pub user_data: MapView<AccountOwner, UserData>,
    
    // Lists: MapView with Vec values
    pub user_list: MapView<AccountOwner, Vec<Item>>,
}

// Always save after modifications
async fn update_state(&mut self) -> Result<(), ViewError> {
    self.counter.set(100);
    self.user_data.insert(&owner, data)?;
    self.save().await?;
    Ok(())
}
```

### 2. Operation Pattern

```rust
// Define operations clearly
pub enum MyOperation {
    Action1 { param1: Type1, param2: Type2 },
    Action2 { param: Type },
}

// Handle in execute_operation
async fn execute_operation(&mut self, operation: MyOperation) {
    match operation {
        MyOperation::Action1 { param1, param2 } => {
            // Validate
            // Update state
            // Emit events
        }
        MyOperation::Action2 { param } => {
            // Handle action2
        }
    }
}
```

### 3. GraphQL Pattern

```rust
// Query: Read data
async fn get_data(&self, owner: AccountOwner) -> Result<Option<Data>, Error> {
    let state = self.state.lock().await;
    Ok(state.data.get(&owner).await?)
}

// Mutation: Schedule operation
async fn create_data(&self, owner: AccountOwner, data: Data) -> Result<Response, Error> {
    let operation = MyOperation::CreateData { owner, data };
    self.runtime.schedule_operation(&operation);
    Ok(Response { success: true })
}

// Subscription: Stream events
async fn stream_events(&self, chain_id: ChainId) -> impl Stream<Item = Event> {
    // Poll state or listen to event stream
}
```

### 4. Error Handling

```rust
// Use Result types
async fn operation(&mut self) -> Result<(), ViewError> {
    // Operations that can fail
    self.state.save().await?;
    Ok(())
}

// Validate input
fn validate_data(data: &Data) -> bool {
    !data.field.is_empty() && data.value > 0
}
```

### 5. Security Best Practices

```rust
// Validate all inputs
if !Self::is_valid(content) {
    return;
}

// Check permissions
if !self.is_authorized(&caller).await? {
    return;
}

// Rate limiting
if self.is_in_cooldown(&user).await? {
    return;
}

// Sanitize user input
let sanitized = content.trim().replace("<script", "");
```

### 6. Frontend Integration Pattern

```javascript
// GraphQL Query
const GET_DATA = gql`
  query GetData($owner: AccountOwner!) {
    getData(owner: $owner) {
      field1
      field2
    }
  }
`;

// GraphQL Mutation
const CREATE_DATA = gql`
  mutation CreateData($owner: AccountOwner!, $data: MyDataInput!) {
    createData(owner: $owner, data: $data) {
      success
      message
    }
  }
`;

// GraphQL Subscription
const STREAM_EVENTS = gql`
  subscription StreamEvents($chainId: ChainId!) {
    streamEvents(chainId: $chainId) {
      field1
      field2
    }
  }
`;
```

---

## Submission Requirements Checklist

For Wavehack submission, ensure:

- [ ] **Compiles and runs successfully**
- [ ] **Includes functional Linera contract**
- [ ] **Project name + description**
- [ ] **Public GitHub repo with README**
- [ ] **Live demo** (one of):
  - Linera Web client library
  - CheCko Wallet
  - Croissant
  - Dockerized template (for local network)
- [ ] **Notes on Linera SDK/features used**
- [ ] **Team member info** (Discord, Wallet Address)
- [ ] **Changelog** for wave submissions

---

## Resources

- **Linera Developer Docs**: https://linera.io/docs
- **GitHub Repository**: https://github.com/linera-io/linera-protocol
- **Buildathon Template**: Check Wavehack platform
- **Developer Workshops**: YouTube Playlist
- **Discord**: Join Linera Discord for support

---

## Tips for Success

1. **Start Simple**: Build core functionality first, add features later
2. **Use GMIC as Reference**: Study the code structure and patterns
3. **Test Locally**: Use local Linera network for development
4. **Focus on Real-Time**: Leverage Linera's instant finality
5. **Document Well**: Clear README helps judges understand your project
6. **Iterate**: Submit to each wave with improvements
7. **Get Feedback**: Use Discord for questions and feedback

---

**Good luck building your Linera application! 🚀**
