
/* Create an Enum StorageType: It should have three variants: Ambient, Refrigerated, and Vacuum.
 */
#[derive(Debug)]
enum StorageType {
    Ambiant,
    Refrigerated,
    Vacuum,
}
//create a struct named Cargo it should have name, quantity, and storage
#[derive(Debug)]
struct Cargo {
    name: String,
    quantity: u32,
    storage: StorageType,
}

    //This below is old way
    /*             let mut inventory: Vec<Cargo> = Vec::new(); 
                    // 1. Add "Oxygen Tanks", 50, Ambient
                    inventory.push(Cargo {
                        name: String::from("Oxygen Tanks"),
                        quantity: 50,
                        storage: StorageType::Ambiant,
                    });
                    // 2. Add "Medical Supplies", 10, Refrigerated
                    inventory.push(Cargo {
                        name: String::from("Medical Supplies"),
                        quantity: 10,
                        storage: StorageType::Refrigerated,
                    });
                    // 3. Add "Fuel Rods", 5, Vacuum
                    inventory.push(Cargo {
                        name: String::from("Fuel Rods"),
                        quantity: 5,
                        storage: StorageType::Vacuum,
                    }); */
    
    // 4. Consume 10 Oxygen Tanks
    
    // 5. List refrigerated items
    
    // 6. Jettison empty cargo


// Write your functions below!

fn main() {
    let mut inventory: Vec<Cargo> = Vec::new();
    //Now add your inventory that you utilize from your functions since they are already called --- add_cargo &mut inventory: 
    add_cargo(&mut inventory, "Oxygen Tanks", 50, StorageType::Ambiant);
    add_cargo(&mut inventory, "Medical Supplies", 10, StorageType::Refrigerated);
    add_cargo(&mut inventory, "Fuel Rods", 5, StorageType::Vacuum);
    
    //utilize our functions
    
    // Consume some oxygen
    consume_supply(&mut inventory, "Oxygen Tanks", 10);

    // List refrigerated

    list_refrigerated(&inventory);

    // Jettison empty

    jettison_empty_cargo(&mut inventory);

    // Optional: print final inventory

    println!("Final inventory: {:?}", inventory);

}

fn consume_supply(inventory: &mut[Cargo], target_name: &str, amount: u32 ) {
    for item in inventory.iter_mut() {
        if item.name == target_name {
            item.quantity -= amount;
            println!("Consumed {} of {}", amount, item.name);
            return;
            }
        }
    }

//essentially here with add_cargo, instead of having to remember to type String::from and StorageType
//we can just give the function the raw ingredients and it handles the assembly.
//This function takes those 4 inputs, build the Cargo struct internally and then calls .push() to put into the vector
fn add_cargo(inventory: &mut Vec<Cargo>, name: &str, quantity: u32, storage: StorageType) {
    let new_item = Cargo {
        name: String::from(name),
        quantity: quantity,
        storage: storage,
    };

    inventory.push(new_item);
}

fn list_refrigerated(inventory: &[Cargo]) {
    println!("Listing refrigerated items:");
    for item in inventory {
        if matches!(item.storage, StorageType::Refrigerated) {
            println!("- {} (quantity: {})", item.name, item.quantity);
        }
    }
}

// jettison_empty_cargo: Uses .retain() to remove any items where the quantity is 0.

fn jettison_empty_cargo(inventory: &mut Vec<Cargo>) {
    inventory.retain(|item| {
        // keep only items where quantity > 0
        
        // if quantity == 0, this returns false → item gets dropped/jettisoned
        item.quantity > 0
    });

    // Optional: nice message
    println!("Jettisoned all empty cargo pods.");
}