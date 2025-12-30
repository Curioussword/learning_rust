//create an array of 3 players with different health / hps
//apply a heal to your squad
//names "solider", "scout", "ghost" all with different hp's such as (30, 10, 0) all described new using :: notation
//this will take 5 functions
// names of functions ----- Player, implied player, fn heal, fn main , finally fn apply_mass_heal
//fn main will contain the array with 3 players and there health deriving off of squad
//fn heal will contain self, and the amount amount. therefore, if we heal we want to cap health at 100 to balance out. We need a if statement.


#[derive(Debug)] // This allows us to print the whole squad at once!
struct Player {
    name: String,
    hp: i32,
    is_alive: bool,
}

impl Player {
    fn new(name: &str, health: i32) -> Player {
        Player {
            name: String::from(name),
            hp: health,
            is_alive: health > 0,
        }
    }

    fn heal(&mut self, amount: i32) {
        if self.is_alive {
            self.hp += amount;
            if self.hp > 100 { self.hp = 100; }
        }
    }
}

fn main() {
    let mut squad = [
        Player::new("soldier", 30),
        Player::new("scout", 10), 
        Player::new("ghost", 0),
    ];

    let living_count = count_survivors(&squad);
    
    println!("Surviving members: {}", living_count);

    println!("Before heal: {:?}", squad);

    print_death_report(&squad);

    apply_mass_heal(&mut squad, 40);

    println!("After heal: {:?}", squad);

    
}

fn apply_mass_heal(list: &mut [Player], amount: i32) {
    for person in list.iter_mut() {
        person.heal(amount);
    }
}

fn count_survivors(list: &[Player]) -> i32 {
    //define counter
    let mut counter = 0;

    for person in list.iter() {
        if person.is_alive {
            counter += 1;
        }
        
    }
    counter
}

fn print_death_report(list: &[Player]) {
    for person in list.iter() {
        if !person.is_alive {
            println!("Alert: {} has fallen!", person.name);
        }
    }
}