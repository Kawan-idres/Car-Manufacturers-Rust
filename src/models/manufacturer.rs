#[derive(Debug, Clone)]
pub struct Manufacturer {
    id: u32,
    name: String,
    country: String,
    founded_year: u32,
}

impl Manufacturer {
    pub fn new(id: u32, name: String, country: String, founded_year: u32) -> Self {
        Manufacturer {
            id,
            name,
            country,
            founded_year,
        }
    }

    pub fn get_id(&self) -> u32 {
        self.id
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_country(&self) -> &str {
        &self.country
    }

    pub fn get_founded_year(&self) -> u32 {
        self.founded_year
    }

    pub fn years_in_business(&self) -> u32 {
        2024 - self.founded_year
    }

    pub fn display(&self) {
        println!(
            "  {} - {} (Founded: {}, {} years in business)",
            self.name,
            self.country,
            self.founded_year,
            self.years_in_business()
        );
    }
}