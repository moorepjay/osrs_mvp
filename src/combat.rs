// The logic for hits, damage calculation, and RNG.
use crate::entities::{Monster, Player};
use rand::Rng;
use std::{thread, time::Duration};

pub fn resolve_encounter(player: &mut Player, monster: &mut Monster) {
    while monster.hp > 0 && player.hp > 0 {
        player.attack(monster);

        if monster.hp > 0 {
            let mut rng = rand::thread_rng();
            // Monster logic lives here now
            if rng.gen_bool(0.3) {
                // Use gen_bool for cleaner logic!
                let damage = rng.gen_range(1..=3);
                player.hp -= damage;
                println!("The {} bites you for {} damage!", monster.name, damage);
            } else {
                println!("The {} misses you!", monster.name);
            }
        }

        thread::sleep(Duration::from_millis(600));
    }
}
