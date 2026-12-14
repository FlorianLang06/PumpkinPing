use crate::constants::prefix::prefix;
use pumpkin_plugin_api::command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs};
use pumpkin_plugin_api::command_wit::{Arg, ArgumentType};
use pumpkin_plugin_api::commands::CommandHandler;
use pumpkin_plugin_api::permission::{Permission, PermissionDefault, PermissionLevel};
use pumpkin_plugin_api::text::{NamedColor, TextComponent};
use pumpkin_plugin_api::{Context, Server};

pub const PERMISSION_PING: &str = "PumpkinPing:command.ping";
pub const PERMISSION_PING_OTHER: &str = "PumpkinPing:command.ping.other";
const PLAYER_ARGUMENT: &str = "player";

struct PingCommandExecutor;
impl CommandHandler for PingCommandExecutor {
    async fn handle(&self, sender: CommandSender, _server: Server, args: ConsumedArgs) -> pumpkin_plugin_api::Result<i32, CommandError> {
        if let Arg::Players(players) = args.get_value(PLAYER_ARGUMENT) {
            if !sender.has_permission(PERMISSION_PING_OTHER.to_string()).await {
                return Err(CommandError::PermissionDenied)
            }

            for player in players {
                let ping = player.get_ping();

                let msg = prefix().add_child(player.get_display_name()
                    .color_named(NamedColor::Green)
                    .add_child(
                         TextComponent::text(" has a ping of ")
                        .color_named(NamedColor::Gray)
                    )
                    .add_child(get_ping_msg_part(ping)));


                sender.send_message(msg);
            }

            return Ok(1);
        }

        match sender.as_player() {
            Some(player) => {
                let ping = player.get_ping();

                let msg = prefix().add_child(TextComponent::text("Your ping is ")
                    .color_named(NamedColor::Gray)
                    .add_child(get_ping_msg_part(ping)));

                sender.send_message(msg);
            }
            None => {
                let mut msg = prefix().add_child(TextComponent::text("You are not a player!")
                    .color_named(NamedColor::Red));

                if sender.has_permission(PERMISSION_PING_OTHER.to_string()).await {
                    let help_message = prefix().add_child(TextComponent::text(" You can use /ping <Playername> to see the ping of a player.")
                        .color_named(NamedColor::Red));

                    msg = msg.add_child(help_message);
                }

                sender.send_message(msg);
            }
        };

        Ok(1)
    }
}

fn get_ping_msg_part(ping: u32) -> TextComponent {
    TextComponent::text(format!("{}ms", ping).as_str())
        .color_named(get_color(ping))
}

fn get_color(ping: u32) -> NamedColor {
    if ping < 30 {
        NamedColor::Green
    } else if ping < 80 {
        NamedColor::Yellow
    } else {
        NamedColor::Red
    }
}

pub async fn register_command(context: &Context) -> pumpkin_plugin_api::Result<()> {
    context.register_permission(&Permission {
        node: PERMISSION_PING_OTHER.to_string(),
        description: "Allows to show ping of other players".to_string(),
        default: PermissionDefault::Op(PermissionLevel::Four),
        children: Vec::new(),
    })?;

    context.register_permission(&Permission {
        node: PERMISSION_PING.to_string(),
        description: "Allows to show own ping".to_string(),
        default: PermissionDefault::Allow,
        children: Vec::new(),
    })?;

    context
        .register_command(init_command_tree(), PERMISSION_PING.to_string())
        .await;

    Ok(())
}

fn init_command_tree() -> Command {
    let names = ["ping".to_string()];
    let description = "Show the ping of a player";

    Command::new(&names, description)
        .then(CommandNode::argument(PLAYER_ARGUMENT, &ArgumentType::Players).execute(PingCommandExecutor))
        .execute(PingCommandExecutor)
}