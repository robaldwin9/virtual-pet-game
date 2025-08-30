pub mod cat {
    use crate::pets::{PetStats, PetTypes, Pets};
    use rand::Rng;
    use serde::{Deserialize, Serialize};

    #[derive(Deserialize, Serialize, Clone)]
    pub struct Cat {
        stats: PetStats,
    }

    impl Cat {
        pub fn new(name: &str) -> Self {
            let mut pet_stats = PetStats::default();
            let mut rng = rand::rng();
            pet_stats.name = String::from(name);
            pet_stats.speed = rng.random_range(30..100);
            pet_stats.strength = rng.random_range(0..10);
            pet_stats.weight = rng.random_range(5..20);
            pet_stats.defense = rng.random_range(30..80);
            pet_stats.intelligence = rng.random_range(30..50);
            pet_stats.hunger = rng.random_range(1..255);
            pet_stats.happiness = rng.random_range(1..255);
            pet_stats.pet_type = PetTypes::Cat;
            Cat { stats: pet_stats }
        }

        pub fn from(pet_stats: PetStats) -> Self {
            Cat { stats: pet_stats }
        }
    }

    impl Pets for Cat {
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
