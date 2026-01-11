// The logic for hits, damage calculation, and RNG.
use crate::entities::{Item, Monster, Player};
use rand::Rng;
use std::{thread, time::Duration};

pub fn resolve_encounter(player: &mut Player, monster: &mut Monster) {
    while monster.hp > 0 && player.hp > 0 {
        player.attack(monster);

        if monster.hp > 0 {
            let mut rng = rand::thread_rng();

            let player_defense = match &player.equipment.armor {
                Some(Item::Armor { defense, .. }) => *defense,
                _ => 0,
            };

            let accuracy_threshold = 40 + (player_defense * 5);

            // 1. Accuracy Check
            let hit_landed = rng.gen_range(1..=100) > accuracy_threshold;

            if hit_landed {
                // 2. Damage Roll (Includes 0 as a possibility, just like OSRS)
                let damage = rng.gen_range(0..=monster.power);
                player.hp -= damage;

                if damage == 0 {
                    println!("The {} hits you for 0 damage!", monster.name);
                } else {
                    println!("The {} hits you for {} damage!", monster.name, damage);
                }
            } else {
                println!("The {} misses you entirely!", monster.name);
            }
        }

        thread::sleep(Duration::from_millis(600));
    }
}
