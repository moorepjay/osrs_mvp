use rand::Rng;
use std::io::{self, Write};

mod combat;
mod entities;
use crate::entities::{Equipment, Item, Monster, Player};

fn spawn_monster(rats_killed: i32) -> Monster {
    if rats_killed >= 2 {
        Monster {
            name: String::from("King Rat (BOSS)"),
            hp: 30,
            min_gold: 20,
            max_gold: 50,
        }
    } else {
        Monster {
            name: String::from("Giant Rat"),
            hp: 15,
            min_gold: 1,
            max_gold: 15,
        }
    }
}

fn main() {
    let mut player = Player {
        name: String::from("Alouris"),
        xp: 200.0, // Updated from your last save
        gold: 81,  // Updated from your last save
        hp: 20,    // Updated from your last save
        max_hp: 20,
        inventory: vec![Item::Trinket {
            name: String::from("Rabbit's Foot"),
            effect: String::from("Luck"),
        }],
        equipment: Equipment {
            weapon: Some(Item::Weapon {
                name: String::from("Wooden Sword"),
                power: 2,
            }),
            armor: None,
            trinket: None,
        },
    };

    let mut monsters_slain = 0; // Lifetime total
    let mut rats_killed = 0; // Trip counter
    let mut in_town = true;

    loop {
        if in_town {
            println!("\n--- TOWN SQUARE ---");
            println!("[1] Hunt Rats | [2] Check Inventory | [3] Eat Food | [4] Quit");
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
                    // Current "Eat" logic - we can modularize this next!
                    let food_index = player
                        .inventory
                        .iter()
                        .position(|item| matches!(item, Item::Food { .. }));
                    if let Some(index) = food_index {
                        let consumed = player.inventory.remove(index);
                        if let Item::Food { heal, .. } = consumed {
                            player.hp = (player.hp + heal).min(player.max_hp);
                            println!("Healed! HP: {}/{}", player.hp, player.max_hp);
                        }
                    } else {
                        println!("No food in inventory!");
                    }
                }
                "4" => break,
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
            monsters_slain += 1;
            rats_killed += 1;

            println!("Defeated {}! Looted {}gp.", monster.name, gold_drop);
            println!("Trip progress: {}/3", rats_killed);
            println!("HP: {}/{}", player.hp, player.max_hp);

            if rats_killed >= 3 {
                println!("\n[Investigation Note]: Trip complete. Returning to town...");
                in_town = true;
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
                if roll <= 100 {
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
                if roll <= 5 {
                    Some(Item::Food {
                        name: String::from("Scraps of Bread"),
                        heal: 1,
                    })
                } else {
                    None
                }
            }
            _ => None,
        }
    }
}
