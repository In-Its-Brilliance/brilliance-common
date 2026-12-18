use serde::{Deserialize, Serialize};

use crate::{commands::command::CommandMatch, plugin_api::player::Player};

use super::PluginEvent;

#[derive(Clone, Serialize, Deserialize)]
pub enum CommandSender {
    Console,
    Player(Player),
}

impl CommandSender {
    pub fn player(client_id: u64) -> Self {
        Self::Player(Player::create(client_id))
    }
}

#[derive(Serialize, Deserialize)]
pub struct CommandEvent {
    args: CommandMatch,
    sender: CommandSender,
}

impl PluginEvent for CommandEvent {
    const EXPORT_NAME: &'static str = "on_command";
}

impl CommandEvent {
    pub fn create(args: CommandMatch, sender: CommandSender) -> Self {
        Self { args, sender }
    }

    pub fn get_args(&self) -> &CommandMatch {
        &self.args
    }

    pub fn get_sender(&self) -> &CommandSender {
        &self.sender
    }
}
