#[derive(Debug)]
enum Status {
    Available,
    CheckedOut,
}

#[derive(Debug)]
struct Book {
    title: String,
    author: String,
    status: Status,
}

fn main() {
    // 1. We keep 'mut' because we ARE going to change the status later
    let mut library: Vec<Book> = vec![
        Book {
            title: String::from("The Rust Programming Language"),
            author: String::from("Steve Klabnik & Carol Nichols"),
            status: Status::Available,
        },
        Book {
            title: String::from("1984"),
            author: String::from("George Orwell"),
            status: Status::Available,
        },
    ];

    println!("--- Initial Library State ---");
    list_available_books(&library);

    // 2. Call the checkout function
    println!("\n--- Checking out '1984' ---");
    checkout_book(&mut library, "1984");

    // 3. Print again to see the change
    println!("\n--- Library State After Checkout ---");
    list_available_books(&library);
    
    println!("\n---Library State after Return---");
    return_a_book(&mut library, "1984");

    println!("\n---Full Library engaged---");
    print_full_library(&library);

    println!("\n---Removing book---");
    remove_book(&mut library, "1984");

    println!("\n---Added new book---");
    add_new_book(&mut library, "1984", "George Orwell");


}

fn list_available_books(library: &[Book]) {
    for book in library {
        if let Status::Available = book.status {
            println!("{} by {}", book.title, book.author);
        }

    }

}

fn checkout_book(library: &mut [Book], title: &str) {
    for book in library {
        if book.title == title {
            book.status = Status::CheckedOut;
            return;
        }
    }
}

    // 3. Return a book by title
    // return_book(???);
fn return_a_book(library: &mut [Book], title: &str) {
    for book in library {
        if book.title == title {
            book.status = Status::Available;
            return println!("returning book: {}", book.title);
        }
    }
}

    // 4. Print the full library state at the end
fn print_full_library(library: &[Book]) {
    for book in library {
        println!("[{:?}], {} by {}", book.status, book.title, book.author);
    }
    println!("{:-<40}", "");
}

   // Removing a book from the collection
fn remove_book(library: &mut Vec<Book>, title: &str) {
    library.retain(|book| book.title != title);
    println!("System update: Removing '{}' from the records.", title);
}

    /* Identify the Type: Book (needs capital 'B').

    Build the Object: Fill out every field in the {}.

    Check the Container: Does the function have &mut Vec access?

    Perform the Action: .push() the whole object. */

fn add_new_book(library: &mut Vec<Book>, title: &str, author: &str) {
    let book_to_add = Book {
        title: String::from(title),
        author: String::from(author),
        status: Status::Available,

    };
    library.push(book_to_add);
    println!("System update: Adding '{}'", title);
}