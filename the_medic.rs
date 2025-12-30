struct Player {
    name: String,
    hp: i32,
    is_alive: bool,
}

impl Player {
    // Method 1: Heal
    fn new(name_input: &str) -> Player {
        Player {
            name: String::from(name_input),
            hp:100,
            is_alive: true,
        }
    }

    // Method 2: Take Damage (MOVE THIS INSIDE THE BRACKETS)
    fn take_damage(&mut self, amount: i32) {
        self.hp -= amount;
        if self.hp <= 0 {
            self.hp = 0; 
            self.is_alive = false;
        }
    }
} // <--- This bracket now closes BOTH functions inside the Player room

fn main() {
    // Look how much cleaner this is!
    let mut user1 = Player::new("Hero");
    let mut user2 = Player::new("Villain");

    user1.take_damage(20);
    user2.take_damage(110);

    println!("{} HP: {}", user1.name, user1.hp);
    println!("{} Alive: {}", user2.name, user2.is_alive);
}