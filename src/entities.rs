// Where our structs live (Player, Monster, etc.)
use rand::Rng;

#[derive(Clone, Debug)]
pub enum Item {
    Weapon { name: String, power: i32 },
    Armor { name: String, defense: i32 },
    Trinket { name: String, effect: String },
    Food { name: String, heal: i32 },
}

#[derive(Debug)]
pub struct Equipment {
    pub weapon: Option<Item>,
    pub armor: Option<Item>,
    pub trinket: Option<Item>,
}

#[derive(Debug)]
pub struct Player {
    pub name: String,
    pub xp: f64,
    pub hp: i32,
    pub max_hp: i32,
    pub gold: i32,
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
}

#[derive(Debug)]
pub struct Monster {
    pub name: String,
    pub hp: i32,
    pub min_gold: i32,
    pub max_gold: i32,
}
