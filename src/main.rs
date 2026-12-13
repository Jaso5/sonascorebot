mod api;
mod command;
mod db;
mod sticker;

use std::{collections::HashMap, thread::sleep, time::Duration};

use crate::{
    api::{
        API,
        api::{Message, MessageContent, Update},
    },
    db::DbClient,
    sticker::init_map,
};

fn main() {
    let mut api = API::new();
    let mut db = DbClient::new();
    let sticker_map = init_map();

    loop {
        let updates = api.get_updates();

        for (_update_id, update) in updates {
            match update {
                Update::Reply(reply, msg) => {
                    if let MessageContent::Sticker(_) = reply.content {
                        sticker_reply(reply, msg, &mut db, &sticker_map);
                    }
                }
                Update::Message(msg) => {
                    if let MessageContent::Text(text) = &msg.content {
                        if text.starts_with("/") {
                            command(msg, &mut db, &mut api);
                        }
                    }
                }
            }
        }

        sleep(Duration::from_millis(100));
    }
}

fn sticker_reply(
    reply: Message,
    msg: Message,
    db: &mut DbClient,
    sticker_map: &HashMap<&str, (&str, i32)>,
) {
    if let MessageContent::Sticker(sticker) = reply.content {
        if let Some((species, value)) = sticker_map.get(&sticker.file_unique_id.as_str()) {
            // println!(
            //     "{} gave {} {} {} points in {}",
            //     reply.user, msg.user, value, species, reply.channel
            // );
            db.add_record(
                reply.id,
                msg.id,
                reply.user.as_str(),
                msg.user.as_str(),
                reply.channel.as_str(),
                reply.channel_id,
                *value,
                &species.to_lowercase().as_str(),
                reply.time,
            );
        } else {
            // println!("Unknown sticker {}", sticker.file_unique_id)
        }
    } else {
        unreachable!()
    }
}

fn command(msg: Message, db: &mut DbClient, api: &mut API) {
    let response = if let MessageContent::Text(text) = msg.content {
        if let Some((command, args)) = text.split_once(" ") {
            let species = match command {
                "/goodkobold@sonascorebot" | "/goodkobold" => "kobold",
                "/goodrat@sonascorebot" | "/goodrat" => "rat",
                _ => "Unknown",
            };

            if species == "Unknown" {
                format!("Unknown command: {}", text)
            } else {
                if let Some(score) = db.get_total(args.trim_start_matches("@"), species) {
                    format!("{} has {} {} points!", args, score, species)
                } else {
                    format!(
                        "{} has never been given {} points, how sad...",
                        args, species
                    )
                }
            }
        } else {
            if text.starts_with("/good") {
                String::from("Please provide a user to check the score of")
            } else {
                String::from("Unknown Command")
            }
        }
    } else {
        unreachable!()
    };

    // println!("{}", response);
    api.reply(msg.channel_id, msg.id, &response);
}
