#![cfg_attr(target_arch = "wasm32", no_main)]

use serde::{Deserialize, Serialize};
use linera_sdk::linera_base_types::{AccountOwner, Timestamp};
use linera_sdk::abi::{ContractAbi, ServiceAbi};
use async_graphql::{InputObject, SimpleObject};
pub type MessageType = String;

#[derive(Clone, Serialize, Deserialize, Debug, SimpleObject, InputObject)]
#[graphql(input_name = "MessageContentInput")]
pub struct MessageContent {
    pub message_type: MessageType,
    pub content: String,
    pub category: Option<String>, // New: Message category (public, private, encrypted)
}

impl MessageContent {
    pub fn is_text(&self) -> bool {
        self.message_type == "text"
    }
    
    pub fn is_image(&self) -> bool {
        self.message_type == "image"
    }
    
    pub fn is_voice(&self) -> bool {
        self.message_type == "voice"
    }
    
    pub fn is_valid_message_type(&self) -> bool {
        matches!(&self.message_type as &str, "text" | "image" | "voice")
    }
    
    pub fn get_category(&self) -> String {
        self.category.clone().unwrap_or_else(|| "public".to_string())
    }
}

pub fn is_valid_message_type(message_type: &str) -> bool {
    matches!(message_type, "text" | "image" | "voice")
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub enum GmMessage {
    Message {
        sender: AccountOwner,
        recipient: Option<AccountOwner>,
        timestamp: Timestamp,
        content: MessageContent,
        reply_to: Option<u64>, // New: Reply to message ID
        message_id: u64,
    },
}

pub struct GmAbi;

impl ContractAbi for GmAbi {
    type Operation = GmOperation;
    type Response = ();
}

impl ServiceAbi for GmAbi {
    type Query = async_graphql::Request;
    type QueryResponse = async_graphql::Response;
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub enum GmOperation {
    SendMessage { 
        sender: AccountOwner, 
        recipient: AccountOwner, 
        content: MessageContent,
        reply_to: Option<u64>,
        inviter: Option<AccountOwner>,
    },
    ReactToMessage {
        sender: AccountOwner,
        message_id: u64,
        reaction: String, // emoji or reaction type
    },
    DeleteMessage {
        sender: AccountOwner,
        message_id: u64,
    },
    ClaimInvitationRewards { sender: AccountOwner },
    SetCooldownEnabled { enabled: bool },
    SetUserProfile { 
        user: AccountOwner, 
        name: Option<String>, 
        avatar: Option<String>,
        bio: Option<String>, // New: User bio
    },
    UpdateMessageCategory {
        sender: AccountOwner,
        message_id: u64,
        category: String,
    },
}

#[derive(Clone, Serialize, Deserialize, Debug, async_graphql::SimpleObject)]
pub struct InvitationRecord {
    pub inviter: AccountOwner,
    pub invitee: AccountOwner,
    pub invited_at: Timestamp,
    pub rewarded: bool,
    pub rewarded_at: Option<Timestamp>,
}

#[derive(Clone, Serialize, Deserialize, Debug, async_graphql::SimpleObject)]
pub struct InvitationStats {
    pub total_invited: u32,
    pub total_rewards: u32,
    pub last_reward_time: Option<Timestamp>,
}

#[derive(Clone, Serialize, Deserialize, Debug, async_graphql::SimpleObject)]
pub struct MessageReaction {
    pub user: AccountOwner,
    pub reaction: String,
    pub timestamp: Timestamp,
}

#[derive(Clone, Serialize, Deserialize, Debug, async_graphql::SimpleObject)]
pub struct MessageMetadata {
    pub message_id: u64,
    pub sender: AccountOwner,
    pub recipient: Option<AccountOwner>,
    pub timestamp: Timestamp,
    pub reply_to: Option<u64>,
    pub reactions: Vec<MessageReaction>,
    pub is_deleted: bool,
    pub category: String,
}
