# Snapmessage - Decentralized Real-Time Messaging Platform

A cutting-edge decentralized messaging application built on Linera blockchain, enabling instant, secure, and real-time communication across microchains.

## 🚀 Project Overview

**Snapmessage** is a next-generation messaging platform that leverages Linera's microchain architecture to deliver instant, secure messaging with on-chain storage and real-time synchronization. Built for the Linera Real-Time Markets Wavehack.

### Key Features

- **⚡ Instant Messaging**: Real-time message delivery with instant finality
- **🔒 Secure Communication**: On-chain message storage with encryption options
- **🎨 Rich Media Support**: Text, images, and voice messages
- **👥 Social Features**: User profiles, reactions, message threads, and leaderboards
- **🌐 Cross-Chain**: Send messages across different Linera chains
- **📊 Analytics**: Message statistics, activity tracking, and user rankings
- **🔐 Privacy Controls**: Message categories (public, private, encrypted)
- **💬 Message Threading**: Reply to messages and create conversation threads

## 📋 Table of Contents

- [Architecture](#architecture)
- [Features](#features)
- [Project Structure](#project-structure)
- [Quick Start](#quick-start)
- [Configuration](#configuration)
- [Development Guide](#development-guide)
- [Technical Details](#technical-details)

## 🏗️ Architecture

### Technology Stack

**Backend**: Rust + Linera SDK with GraphQL API  
**Frontend**: React + Vite with Tailwind CSS  
**Storage**: On-chain state + IPFS for media files  
**State Management**: Linera Views (MapView, RegisterView)

### System Components

- **UI Layer**: Modern messaging interface with real-time updates
- **GraphQL API**: Queries, mutations, and real-time subscriptions
- **Smart Contract**: Message handling, validation, and state management
- **Storage**: On-chain data + IPFS for large media files

## ✨ Features

### Core Messaging

- **Multi-format Messages**: Text, images, and voice recordings
- **Message Reactions**: React to messages with emojis
- **Message Threading**: Reply to messages and create conversation threads
- **Message Categories**: Organize messages by category (public, private, encrypted)
- **Message Search**: Search through message history
- **Cross-chain Delivery**: Send messages across different Linera chains

### User Experience

- **User Profiles**: Customizable usernames, avatars, and bios
- **Real-time Updates**: Live message synchronization via GraphQL subscriptions
- **Activity Feed**: View all messages in real-time
- **Notifications**: Get notified of new messages and reactions
- **Leaderboards**: See top users and most active chains

### Security & Privacy

- **Content Validation**: XSS protection and content filtering
- **Rate Limiting**: Cooldown system to prevent spam
- **Message Encryption**: Optional encryption for sensitive messages
- **Access Control**: Whitelist system for privileged operations

## 📁 Project Structure

```
snapmessage/
├── src/                          # Rust smart contract source
│   ├── lib.rs                    # Core types and ABI definitions
│   ├── contract.rs               # Contract implementation
│   ├── service.rs                # GraphQL service
│   └── state.rs                  # State management
├── web-frontend/                 # React frontend application
│   ├── src/
│   │   ├── components/           # React components
│   │   │   ├── MessageList.js    # Message display component
│   │   │   ├── MessageComposer.js # Message input component
│   │   │   ├── UserProfile.js    # User profile management
│   │   │   └── ReactionPicker.js # Reaction selection
│   │   ├── pages/                # Page components
│   │   │   ├── Dashboard.js      # Main messaging interface
│   │   │   ├── Leaderboard.js    # User rankings
│   │   │   └── Settings.js       # Application settings
│   │   ├── providers/            # Context providers
│   │   │   ├── GraphQLProvider.js # GraphQL client
│   │   │   └── WalletProvider.js  # Wallet integration
│   │   ├── services/             # Business logic
│   │   │   └── MessageOperations.js # GraphQL operations
│   │   └── App.js                # Main application component
│   ├── public/                   # Static assets
│   └── package.json              # Node dependencies
├── Cargo.toml                    # Rust dependencies
├── run.bash                      # Setup and run script
└── README.md                     # This file
```

## 🚀 Quick Start

### Prerequisites

- **Rust**: Latest stable version
- **Node.js**: v16 or higher
- **npm** or **pnpm**: Package manager
- **Linera SDK**: Installed and configured
- **Pinata Account**: Free account for IPFS storage (optional)

### Installation

1. **Clone the repository**
   ```bash
   git clone <repository-url>
   cd snapmessage
   ```

2. **Make the run script executable**
   ```bash
   chmod +x run.bash
   ```

3. **Run the application**
   ```bash
   ./run.bash
   ```

The script will automatically:
- Set up the Linera wallet
- Request a new chain from the faucet
- Build WASM modules
- Publish the application
- Start the backend service (port 8080)
- Start the frontend (port 3000)

### Access the Application

After running the script, you can access:

- **Frontend**: `http://localhost:3000/[CHAIN_ID]?app=[APP_ID]&owner=[OWNER_ID]&port=8080`
- **GraphQL API**: `http://localhost:8080/chains/[CHAIN_ID]/applications/[APP_ID]`

## 🌐 Deploying to Testnet Conway

For Wavehack submission, you **must** deploy to Testnet Conway (not local network).

### Quick Deployment Steps

1. **Initialize wallet for Testnet Conway**:
   ```bash
   linera wallet init --faucet https://faucet.testnet-conway.linera.net
   linera wallet request-chain --faucet https://faucet.testnet-conway.linera.net
   ```

2. **Build the project**:
   ```bash
   cargo build --release --target wasm32-unknown-unknown
   ```

3. **Publish modules to Testnet Conway**:
   ```bash
   linera publish-module target/wasm32-unknown-unknown/release/gm_{contract,service}.wasm
   ```

4. **Create application on Testnet Conway**:
   ```bash
   linera create-application <MODULE_ID> <CHAIN_ID> --json-argument '{}'
   ```

5. **Run service connected to Testnet Conway**:
   ```bash
   linera service --port 8080
   ```

6. **Set up frontend**:
   ```bash
   cd web-frontend
   # Create .env file with your Chain ID, App ID, Owner ID
   npm install
   npm run dev
   ```

### Detailed Deployment Guide

For complete instructions, see **[TESTNET_CONWAY_DEPLOYMENT.md](TESTNET_CONWAY_DEPLOYMENT.md)**.

This guide includes:
- Step-by-step deployment instructions
- Troubleshooting common issues
- Verification steps
- Checklist for submission

### Deployment Checklist

Before submitting, verify everything using **[DEPLOYMENT_CHECKLIST.md](DEPLOYMENT_CHECKLIST.md)**.

## ⚙️ Configuration

### Environment Variables

Create a `.env` file in `web-frontend/` with the following variables:

```bash
# Linera Configuration
VITE_CHAIN_ID=your_chain_id
VITE_APP_ID=your_app_id
VITE_OWNER_ID=your_owner_id
VITE_PORT=8080
VITE_HOST=localhost

# Pinata IPFS Configuration (Optional)
VITE_PINATA_API_KEY=your_pinata_api_key
VITE_PINATA_SECRET_API_KEY=your_pinata_secret_api_key
```

## 🛠️ Development Guide

### Building the Project

**Build WASM modules:**
```bash
cargo build --release --target wasm32-unknown-unknown
```

**Publish modules:**
```bash
linera publish-module target/wasm32-unknown-unknown/release/snapmessage_{contract,service}.wasm
```

**Start development server:**
```bash
cd web-frontend
npm install
npm run dev
```

### Adding New Features

1. **Update Types** (`src/lib.rs`): Define new data structures
2. **Update Contract** (`src/contract.rs`): Implement business logic
3. **Update Service** (`src/service.rs`): Add GraphQL queries/mutations
4. **Update Frontend**: Add UI components and integrate with GraphQL

## 📚 API Reference

### GraphQL Queries

#### Get Messages
```graphql
query GetMessages($sender: AccountOwner!) {
  getMessages(sender: $sender) {
    messageId
    sender
    recipient
    content {
      messageType
      content
      category
    }
    timestamp
    reactions {
      user
      reaction
    }
  }
}
```

#### Get User Profile
```graphql
query GetUserProfile($user: AccountOwner!) {
  getUserProfile(user: $user) {
    name
    avatar
    bio
  }
}
```

### GraphQL Mutations

#### Send Message
```graphql
mutation SendMessage(
  $sender: AccountOwner!
  $recipient: AccountOwner!
  $content: MessageContentInput!
  $replyTo: Int
) {
  sendMessage(
    sender: $sender
    recipient: $recipient
    content: $content
    replyTo: $replyTo
  ) {
    success
    message
    messageId
  }
}
```

#### React to Message
```graphql
mutation ReactToMessage(
  $sender: AccountOwner!
  $messageId: Int!
  $reaction: String!
) {
  reactToMessage(
    sender: $sender
    messageId: $messageId
    reaction: $reaction
  ) {
    success
    message
  }
}
```

## 🔬 Technical Details

### Smart Contract Architecture

#### State Management

The contract uses Linera's View system for efficient state management:

- **MapView**: Key-value storage for indexed data
  - Messages, user profiles, reactions, statistics
- **RegisterView**: Single-value storage
  - Total message count, owner, configuration flags

#### Message Flow

1. User composes message in frontend
2. Frontend validates content
3. GraphQL mutation sends to service
4. Service schedules operation
5. Contract executes operation
6. State updated on-chain
7. Event emitted to stream
8. Frontend receives update via subscription
9. UI updates with new message

### Security Measures

- **XSS Prevention**: Content sanitization
- **Input Validation**: Length limits and format checks
- **Rate Limiting**: Cooldown system
- **Access Control**: Whitelist for admin operations

## 🎯 Future Enhancements

- [ ] Group messaging and channels
- [ ] End-to-end encryption
- [ ] Message editing and deletion
- [ ] Advanced search with filters
- [ ] Message forwarding
- [ ] Custom themes and personalization
- [ ] Mobile app (React Native)
- [ ] Bot integrations
- [ ] NFT profile pictures
- [ ] Token rewards system

## 📄 License

This project is part of the Linera Buildathon submission. Please refer to the Linera project license for usage terms.

## 🤝 Contributing

Contributions are welcome! Please follow these guidelines:

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Test thoroughly
5. Submit a pull request

## 📞 Support

For issues, questions, or suggestions:
- Check the troubleshooting section
- Review the Linera documentation
- Open an issue on the repository
- Join the Linera Discord community

---

**Built with ❤️ for the Linera Real-Time Markets Wavehack**
