pub mod lizard {
    use crate::pets::{PetStats, PetTypes, Pets};
    use rand::Rng;
    use serde::{Deserialize, Serialize};

    #[derive(Deserialize, Serialize, Clone)]
    pub struct Lizard {
        stats: PetStats,
    }

    impl Lizard {
        pub fn new(name: &str) -> Self {
            let mut rng = rand::rng();
            let mut pet_stats = PetStats::default();
            pet_stats.name = String::from(name);
            pet_stats.speed = rng.random_range(1..10);
            pet_stats.strength = rng.random_range(1..10);
            pet_stats.weight = rng.random_range(1..10);
            pet_stats.defense = rng.random_range(1..10);
            pet_stats.intelligence = rng.random_range(1..20);
            pet_stats.happiness = rng.random_range(1..255);
            pet_stats.hunger = 0;
            pet_stats.pet_type = PetTypes::Lizard;
            Lizard { stats: pet_stats }
        }

        pub fn from(pet_stats: PetStats) -> Self {
            Lizard { stats: pet_stats }
        }
    }

    impl Pets for Lizard {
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
