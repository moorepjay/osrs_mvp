// CURRENT main.rs
use rand::Rng;
use std::io::{self, Write};

mod combat;
mod entities;
use crate::entities::{Equipment, Item, Monster, Player};

fn spawn_monster(rats_killed: i32) -> Monster {
    if rats_killed >= 2 {
        Monster {
            name: String::from("King Rat (BOSS)"),
            hp: 19,
            min_gold: 20,
            max_gold: 50,
            power: 5,
        }
    } else {
        Monster {
            name: String::from("Giant Rat"),
            hp: 15,
            min_gold: 1,
            max_gold: 15,
            power: 3,
        }
    }
}

fn main() {
    // Check for existing Case File (Save Game)
    let mut player = if let Ok(data) = std::fs::read_to_string("savegame.json") {
        serde_json::from_str(&data).unwrap_or_else(|_| {
            println!("[System]: Save file corrupted. Starting fresh.");
            Player::new("Alouris")
        })
    } else {
        // Fallback if no save file exists
        Player::new("Alouris")
    };

    let mut rats_killed = 0; // Trip counter
    let mut in_town = true;

    loop {
        if in_town {
            println!("\n--- TOWN SQUARE ---");
            println!(
                "[1] Hunt Rats | [2] Check Inventory | [3] Eat Food | [4] Quit | [5] Equip Gear | [6] View Stats"
            );
            print!(">> ");
            io::stdout().flush().unwrap();

            let mut choice = String::new();
            io::stdin().read_line(&mut choice).unwrap();

            match choice.trim() {
                "1" => {
                    in_town = false;
                    rats_killed = 0; // Reset trip counter
                }
                "2" => player.display_inventory(),
                "3" => {
                    player.eat_food();
                }
                "4" => break,
                "5" => {
                    if player.inventory.is_empty() {
                        println!("Your inventory is empty.");
                    } else {
                        println!("Select an item to equip:");
                        for (i, item) in player.inventory.iter().enumerate() {
                            println!("[{}] {:?}", i, item);
                        }

                        let mut item_choice = String::new();
                        io::stdin().read_line(&mut item_choice).unwrap();
                        if let Ok(idx) = item_choice.trim().parse::<usize>() {
                            player.equip_item(idx);
                        }
                    }
                }
                "6" => {
                    player.display_stats();
                }
                _ => println!("Invalid choice."),
            }
            continue;
        }

        // --- THE HUNT BEGINS ---
        if rats_killed == 2 {
            println!("\n!!! WARNING: A giant shadow looms... IT'S THE KING RAT !!!");
        } else {
            println!("\n[Log]: Another Giant Rat scurries out of the darkness...");
        }

        let mut monster = spawn_monster(rats_killed);
        combat::resolve_encounter(&mut player, &mut monster);

        if player.hp <= 0 {
            println!("\n--- YOU DIED ---");
            break;
        } else {
            let mut rng = rand::thread_rng();
            let gold_drop = rng.gen_range(monster.min_gold..=monster.max_gold);

            let loot = roll_loot(&monster.name);
            if let Some(found_item) = loot {
                println!("!!! LOOT !!! You found a {:?}!", found_item);
                player.inventory.push(found_item);
            }

            player.gold += gold_drop;
            player.xp += 50.0;
            rats_killed += 1;
            player.monsters_slain += 1;

            println!("Defeated {}! Looted {}gp.", monster.name, gold_drop);
            println!("Trip progress: {}/3", rats_killed);
            println!("HP: {}/{}", player.hp, player.max_hp);

            if rats_killed >= 3 {
                println!("\n[Investigation Note]: Trip complete. Returning to town...");
                in_town = true;
                save_game(&player);
                println!("[System]: Progress auto-saved.");
            } else {
                println!("\n[System]: Prepare for the next encounter... (Press Enter)");
                let mut pause = String::new();
                io::stdin().read_line(&mut pause).unwrap();
            }
        }
    }

    fn roll_loot(monster_name: &str) -> Option<Item> {
        let mut rng = rand::thread_rng();
        let roll = rng.gen_range(1..=100); // We'll use a 100-point scale for "Weights"

        match monster_name {
            "King Rat (BOSS)" => {
                // 33% chance for Training Armor
                if roll <= 33 {
                    Some(Item::Armor {
                        name: String::from("Training Armor"),
                        defense: 2,
                    })
                } else {
                    None
                }
            }
            "Giant Rat" => {
                // Let's give standard rats a 5% chance to drop bread
                if roll <= 50 {
                    Some(Item::Food {
                        name: String::from("Scraps of Bread"),
                        heal: 10,
                    })
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    fn save_game(player: &entities::Player) {
        if let Ok(json) = serde_json::to_string(player) {
            let _ = std::fs::write("savegame.json", json);
        }
    }
}
