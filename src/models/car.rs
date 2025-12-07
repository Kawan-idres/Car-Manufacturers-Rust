#[derive(Debug, Clone)]
pub struct Car {
    id: u32,
    manufacturer_id: u32,
    model: String,
    year: u32,
    price: f64,
    color: String,
}

impl Car {
    pub fn new(
        id: u32,
        manufacturer_id: u32,
        model: String,
        year: u32,
        price: f64,
        color: String,
    ) -> Self {
        Car {
            id,
            manufacturer_id,
            model,
            year,
            price,
            color,
        }
    }

    pub fn get_id(&self) -> u32 {
        self.id
    }

    pub fn get_manufacturer_id(&self) -> u32 {
        self.manufacturer_id
    }

    pub fn get_model(&self) -> &str {
        &self.model
    }

    pub fn get_year(&self) -> u32 {
        self.year
    }

    pub fn get_price(&self) -> f64 {
        self.price
    }

    pub fn get_color(&self) -> &str {
        &self.color
    }

    pub fn is_vintage(&self) -> bool {
        2024 - self.year >= 25
    }

    pub fn apply_discount(&mut self, percent: f64) {
        if percent > 0.0 && percent <= 100.0 {
            self.price = self.price * (1.0 - percent / 100.0);
        }
    }

    pub fn display(&self) {
        println!(
            "  {} {} ({}) - ${:.2} {}",
            self.year,
            self.model,
            self.color,
            self.price,
            if self.is_vintage() { "[Vintage]" } else { "" }
        );
    }
}