pub mod snake {
    use crate::pets::{PetStats, PetTypes, Pets};
    use rand::Rng;
    use serde::{Deserialize, Serialize};

    #[derive(Deserialize, Serialize, Clone)]
    pub struct Snake {
        stats: PetStats,
    }

    impl Snake {
        pub fn new(name: &str) -> Self {
            let mut rng = rand::rng();
            let mut pet_stats = PetStats::default();
            pet_stats.name = String::from(name);
            pet_stats.speed = rng.random_range(1..150);
            pet_stats.strength = rng.random_range(1..50);
            pet_stats.weight = rng.random_range(1..255);
            pet_stats.defense = rng.random_range(1..50);
            pet_stats.intelligence = rng.random_range(1..15);
            pet_stats.hunger = rng.random_range(1..255);
            pet_stats.happiness = rng.random_range(1..255);
            pet_stats.pet_type = PetTypes::Snake;
            Snake { stats: pet_stats }
        }

        pub fn from(pet_stats: PetStats) -> Self {
            Snake { stats: pet_stats }
        }
    }

    impl Pets for Snake {
        fn pet_stats_mut(&mut self) -> &mut PetStats {
            &mut self.stats
        }
        fn pet_stats(self) -> PetStats {
            self.stats
        }
        fn get_name(self) -> String {
            self.pet_stats().name
        }
    }
}
