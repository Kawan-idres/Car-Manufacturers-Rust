use crate::models::{Car, Manufacturer};
use std::collections::HashMap;

pub struct Database {
    manufacturers: HashMap<u32, Manufacturer>,
    cars: HashMap<u32, Car>,
    next_manufacturer_id: u32,
    next_car_id: u32,
}

impl Database {
    pub fn new() -> Self {
        Database {
            manufacturers: HashMap::new(),
            cars: HashMap::new(),
            next_manufacturer_id: 1,
            next_car_id: 1,
        }
    }

    // ==================== MANUFACTURER METHODS ====================

    pub fn add_manufacturer(
        &mut self,
        name: String,
        country: String,
        founded_year: u32,
    ) -> u32 {
        let id = self.next_manufacturer_id;
        let manufacturer = Manufacturer::new(id, name, country, founded_year);
        self.manufacturers.insert(id, manufacturer);
        self.next_manufacturer_id += 1;
        id
    }

    pub fn get_manufacturer(&self, id: u32) -> Option<&Manufacturer> {
        self.manufacturers.get(&id)
    }

    pub fn get_all_manufacturers(&self) -> Vec<&Manufacturer> {
        self.manufacturers.values().collect()
    }

    pub fn total_manufacturers(&self) -> usize {
        self.manufacturers.len()
    }

    // ==================== CAR METHODS ====================

    pub fn add_car(
        &mut self,
        manufacturer_id: u32,
        model: String,
        year: u32,
        price: f64,
        color: String,
    ) -> Result<u32, String> {
        // Validate manufacturer exists
        if !self.manufacturers.contains_key(&manufacturer_id) {
            return Err("Manufacturer not found!".to_string());
        }

        let id = self.next_car_id;
        let car = Car::new(id, manufacturer_id, model, year, price, color);
        self.cars.insert(id, car);
        self.next_car_id += 1;
        Ok(id)
    }

    pub fn get_car(&self, id: u32) -> Option<&Car> {
        self.cars.get(&id)
    }

    pub fn get_car_mut(&mut self, id: u32) -> Option<&mut Car> {
        self.cars.get_mut(&id)
    }

    pub fn get_all_cars(&self) -> Vec<&Car> {
        self.cars.values().collect()
    }

    pub fn get_cars_by_manufacturer(&self, manufacturer_id: u32) -> Vec<&Car> {
        self.cars
            .values()
            .filter(|car| car.get_manufacturer_id() == manufacturer_id)
            .collect()
    }

    pub fn total_cars(&self) -> usize {
        self.cars.len()
    }

    // ==================== SEARCH METHODS ====================

    pub fn search_by_price(&self, min: f64, max: f64) -> Vec<&Car> {
        self.cars
            .values()
            .filter(|car| car.get_price() >= min && car.get_price() <= max)
            .collect()
    }

    pub fn get_vintage_cars(&self) -> Vec<&Car> {
        self.cars.values().filter(|car| car.is_vintage()).collect()
    }

    pub fn search_by_color(&self, color: &str) -> Vec<&Car> {
        self.cars
            .values()
            .filter(|car| car.get_color().to_lowercase() == color.to_lowercase())
            .collect()
    }

    // ==================== STATISTICS ====================

    pub fn average_price(&self) -> f64 {
        if self.cars.is_empty() {
            return 0.0;
        }
        let total: f64 = self.cars.values().map(|car| car.get_price()).sum();
        total / self.cars.len() as f64
    }

    pub fn most_expensive_car(&self) -> Option<&Car> {
        self.cars
            .values()
            .max_by(|a, b| a.get_price().partial_cmp(&b.get_price()).unwrap())
    }

    pub fn cheapest_car(&self) -> Option<&Car> {
        self.cars
            .values()
            .min_by(|a, b| a.get_price().partial_cmp(&b.get_price()).unwrap())
    }
}

impl Default for Database {
    fn default() -> Self {
        Self::new()
    }
}