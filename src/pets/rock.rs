pub mod rock {
    use crate::pets::{PetStats, PetTypes, Pets};
    use rand::Rng;
    use serde::{Deserialize, Serialize};

    #[derive(Deserialize, Serialize, Clone)]
    pub struct Rock {
        stats: PetStats,
    }

    impl Rock {
        pub fn new(name: &str) -> Self {
            let mut pet_stats = PetStats::default();
            let mut rng = rand::rng();
            pet_stats.name = String::from(name);
            pet_stats.speed = 0;
            pet_stats.strength = 1;
            pet_stats.weight = rng.random_range(1..255);
            pet_stats.defense = rng.random_range(0..150);
            pet_stats.intelligence = 0;
            pet_stats.hunger = 0;
            pet_stats.happiness = 0;
            pet_stats.pet_type = PetTypes::Rock;
            Rock { stats: pet_stats }
        }

        pub fn from(pet_stats: PetStats) -> Self {
            Rock { stats: pet_stats }
        }
    }

    impl Pets for Rock {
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
