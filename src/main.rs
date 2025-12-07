use car_manufacturers::*;
use car_manufacturers::utils::{print_success, print_stats};

fn main() {
    print_header("🚗 CAR MANUFACTURERS SYSTEM 🚗");

    // Create database
    let mut db = Database::new();

    // Seed data
    seed_database(&mut db);

    // Display statistics
    show_statistics(&db);

    // Display all manufacturers
    show_all_manufacturers(&db);

    // Display all cars
    show_all_cars(&db);

    // Show cars by manufacturer
    show_cars_by_manufacturer(&db);

    // Search examples
    perform_searches(&db);

    // Update examples
    perform_updates(&mut db);

    print_header("✅ PROGRAM COMPLETE");
    println!();
}

fn seed_database(db: &mut Database) {
    print_header("➕ SEEDING DATABASE");

    // Add manufacturers
    let toyota_id = db.add_manufacturer(
        "Toyota".to_string(),
        "Japan".to_string(),
        1937,
    );
    print_success(&format!("Added Toyota (ID: {})", toyota_id));

    let ford_id = db.add_manufacturer(
        "Ford".to_string(),
        "USA".to_string(),
        1903,
    );
    print_success(&format!("Added Ford (ID: {})", ford_id));

    let bmw_id = db.add_manufacturer(
        "BMW".to_string(),
        "Germany".to_string(),
        1916,
    );
    print_success(&format!("Added BMW (ID: {})", bmw_id));

    let tesla_id = db.add_manufacturer(
        "Tesla".to_string(),
        "USA".to_string(),
        2003,
    );
    print_success(&format!("Added Tesla (ID: {})", tesla_id));

    // Add cars
    println!();
    
    // Toyota cars
    db.add_car(toyota_id, "Camry".to_string(), 2023, 25000.0, "Silver".to_string()).unwrap();
    db.add_car(toyota_id, "Corolla".to_string(), 2022, 20000.0, "White".to_string()).unwrap();
    db.add_car(toyota_id, "RAV4".to_string(), 2024, 30000.0, "Blue".to_string()).unwrap();
    print_success("Added 3 Toyota cars");

    // Ford cars
    db.add_car(ford_id, "Mustang".to_string(), 2023, 35000.0, "Red".to_string()).unwrap();
    db.add_car(ford_id, "F-150".to_string(), 2022, 40000.0, "Black".to_string()).unwrap();
    db.add_car(ford_id, "Model T".to_string(), 1920, 5000.0, "Black".to_string()).unwrap();
    print_success("Added 3 Ford cars");

    // BMW cars
    db.add_car(bmw_id, "3 Series".to_string(), 2023, 45000.0, "Gray".to_string()).unwrap();
    db.add_car(bmw_id, "X5".to_string(), 2024, 60000.0, "White".to_string()).unwrap();
    print_success("Added 2 BMW cars");

    // Tesla cars
    db.add_car(tesla_id, "Model 3".to_string(), 2023, 42000.0, "Blue".to_string()).unwrap();
    db.add_car(tesla_id, "Model S".to_string(), 2024, 80000.0, "Red".to_string()).unwrap();
    db.add_car(tesla_id, "Model X".to_string(), 2023, 90000.0, "White".to_string()).unwrap();
    print_success("Added 3 Tesla cars");
}

fn show_statistics(db: &Database) {
    print_header("📊 DATABASE STATISTICS");
    
    print_stats("Total Manufacturers", db.total_manufacturers());
    print_stats("Total Cars", db.total_cars());
    print_stats("Average Car Price", format!("${:.2}", db.average_price()));
    print_stats("Vintage Cars", db.get_vintage_cars().len());
    
    if let Some(car) = db.most_expensive_car() {
        print_stats("Most Expensive", format!("{} {} - ${:.2}", 
            car.get_year(), car.get_model(), car.get_price()));
    }
    
    if let Some(car) = db.cheapest_car() {
        print_stats("Cheapest", format!("{} {} - ${:.2}", 
            car.get_year(), car.get_model(), car.get_price()));
    }
}

fn show_all_manufacturers(db: &Database) {
    print_header("🏭 ALL MANUFACTURERS");
    
    for manufacturer in db.get_all_manufacturers() {
        manufacturer.display();
    }
}

fn show_all_cars(db: &Database) {
    print_header("🚗 ALL CARS");
    
    for car in db.get_all_cars() {
        car.display();
    }
}

fn show_cars_by_manufacturer(db: &Database) {
    print_header("🔍 CARS BY MANUFACTURER");
    
    for manufacturer in db.get_all_manufacturers() {
        print_section(&format!("{} Cars", manufacturer.get_name()));
        
        let cars = db.get_cars_by_manufacturer(manufacturer.get_id());
        
        if cars.is_empty() {
            println!("  No cars found");
        } else {
            for car in cars {
                car.display();
            }
        }
    }
}

fn perform_searches(db: &Database) {
    print_header("💰 SEARCH: CARS UNDER $30,000");
    
    let affordable = db.search_by_price(0.0, 30000.0);
    
    if affordable.is_empty() {
        println!("  No cars found in this price range");
    } else {
        for car in affordable {
            car.display();
        }
    }
    
    print_header("💎 SEARCH: LUXURY CARS (Over $50,000)");
    
    let luxury = db.search_by_price(50000.0, f64::MAX);
    
    if luxury.is_empty() {
        println!("  No luxury cars found");
    } else {
        for car in luxury {
            car.display();
        }
    }
    
    print_header("🏛️  VINTAGE CARS (25+ years old)");
    
    let vintage = db.get_vintage_cars();
    
    if vintage.is_empty() {
        println!("  No vintage cars found");
    } else {
        for car in vintage {
            car.display();
        }
    }
}

fn perform_updates(db: &mut Database) {
    print_header("🎉 APPLYING DISCOUNTS");
    
    // Apply discount to first car
    if let Some(car) = db.get_car_mut(1) {
        println!("\n  Before discount:");
        println!("    Model: {} {}", car.get_year(), car.get_model());
        println!("    Price: ${:.2}", car.get_price());
        
        car.apply_discount(10.0);
        
        println!("\n  After 10% discount:");
        println!("    New Price: ${:.2}", car.get_price());
    }
}