// CURRENT entities.rs
use rand::Rng;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum Item {
    Weapon { name: String, power: i32 },
    Armor { name: String, defense: i32 },
    Trinket { name: String, effect: String },
    Food { name: String, heal: i32 },
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Equipment {
    pub weapon: Option<Item>,
    pub armor: Option<Item>,
    pub trinket: Option<Item>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Player {
    pub name: String,
    pub xp: f64,
    pub hp: i32,
    pub max_hp: i32,
    pub gold: i32,
    pub monsters_slain: i32,
    pub inventory: Vec<Item>, // This is our 10-slot "bag"
    pub equipment: Equipment,
}

impl Player {
    pub fn attack(&self, monster: &mut Monster) {
        let mut rng = rand::thread_rng();

        // Get weapon power from equipped weapon.
        let weapon_power = match &self.equipment.weapon {
            Some(Item::Weapon { power, .. }) => *power,
            _ => 0,
        };

        // Accuracy Roll
        if rng.gen_bool(0.5) {
            let damage = rng.gen_range(1..=5) + weapon_power;
            monster.hp -= damage;

            println!("You hit the {} for {}!", monster.name, damage);
        } else {
            println!("You missed the {}!", monster.name);
        }

        if monster.hp < 0 {
            monster.hp = 0;
        }
    }

    pub fn display_inventory(&self) {
        println!("\n--- {}'s Inventory ---", self.name);
        if self.inventory.is_empty() {
            println!("(The bag is empty)")
        } else {
            // we loop through the list and 'match' each item to print it niely
            for (index, item) in self.inventory.iter().enumerate() {
                match item {
                    Item::Weapon { name, power } => {
                        println!("{}. {} (Atk: +{})", index + 1, name, power)
                    }
                    Item::Armor { name, defense } => {
                        println!("{}. {} (Def: +{})", index + 1, name, defense)
                    }
                    Item::Trinket { name, .. } => println!("{}. {} (Trinket)", index + 1, name),
                    Item::Food { name, heal } => {
                        println!("{}. {} (Heals: {})", index + 1, name, heal)
                    }
                }
            }
        }
        println!("Gold: {}gp", self.gold);
    }
    pub fn equip_item(&mut self, item_index: usize) {
        // 1. Remove the item from inventory
        let item = self.inventory.remove(item_index);

        // 2. Place it in the correct slot & handle the "Old" item
        match item {
            Item::Armor { .. } => {
                // If we were already wearing something, put it back in the bag
                if let Some(old_armor) = self.equipment.armor.take() {
                    self.inventory.push(old_armor);
                }
                println!("You put on the {:?}.", item);
                self.equipment.armor = Some(item);
            }
            Item::Weapon { .. } => {
                if let Some(old_weapon) = self.equipment.weapon.take() {
                    self.inventory.push(old_weapon);
                }
                println!("You brandish the {:?}.", item);
                self.equipment.weapon = Some(item);
            }
            //TODO: Add Trinket
            _ => {
                println!("You can't equip that!");
                self.inventory.push(item); // Put it back!
            }
        }
    }

    pub fn new(name: &str) -> Self {
        Self {
            name: String::from(name),
            xp: 0.0,
            hp: 30,
            max_hp: 30,
            gold: 0,
            monsters_slain: 0,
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
        }
    }

    pub fn eat_food(&mut self) {
        let food_index = self
            .inventory
            .iter()
            .position(|item| matches!(item, Item::Food { .. }));

        if let Some(index) = food_index {
            let consumed = self.inventory.remove(index);
            if let Item::Food { name, heal } = consumed {
                self.hp = (self.hp + heal).min(self.max_hp);
                println!(
                    "You eat the {} and feel better! HP: {}/{}",
                    name, self.hp, self.max_hp
                );
            }
        } else {
            println!("Search your bags all you want, investigator—you're out of food!");
        }
    }

    pub fn display_stats(&self) {
        let defense_bonus = match &self.equipment.armor {
            Some(Item::Armor { defense, .. }) => *defense,
            _ => 0,
        };

        println!("\n--- {}'S PERSONNEL FILE ---", self.name.to_uppercase());
        println!("HP: {}/{}", self.hp, self.max_hp);
        println!("Gold: {}gp", self.gold);
        println!("Experience: {}", self.xp);
        println!("Monsters Slain: {}", self.monsters_slain);
        println!("Defense Bonus: +{}", defense_bonus);
        println!("--------------------------");
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Monster {
    pub name: String,
    pub hp: i32,
    pub min_gold: i32,
    pub max_gold: i32,
    pub power: i32,
}
