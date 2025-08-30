use std::fmt;
use rand::distr::Distribution;
use rand::Rng;
use rand_distr::Standard;

pub enum Places {
    WhisperingWaterfall,
    StarlitMeadow,
    AncientRuins,
    MysticalLake,
    EchoingCaves,
    EnchantedForest,
    SunsetCliffs,
    ForgottenAppleOrchard,
    WishingWell,
    TinklingStream,
    CrimsonCanyon,
}

impl Places {
    pub fn random_location() -> Places {
        rand::rng().sample(Standard)
    }
    pub fn name(&self) -> &'static str {
        match self {
            Places::WhisperingWaterfall => "Whispering Waterfall",
            Places::StarlitMeadow => "Starlit Meadow",
            Places::AncientRuins => "Ancient Ruins",
            Places::MysticalLake => "Mystical Lake",
            Places::EchoingCaves => "Echoing Caves",
            Places::EnchantedForest => "Enchanted Forest",
            Places::SunsetCliffs => "Sunset Cliffs",
            Places::ForgottenAppleOrchard => "Forgotten Apple or chard",
            Places::WishingWell => "Wishing Well",
            Places::TinklingStream => "Tinkling Stream",
            Places::CrimsonCanyon => "Crimson Canyon",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            Places::WhisperingWaterfall => "A towering waterfall hidden deep within the forest, known for its melodic echoes. Occasionally, vivid rainbows materialize in the mist.",
            Places::StarlitMeadow => "A tranquil meadow that at night glows faintly with bioluminescent flowers, making it a mesmerizing spot for stargazing and pet meditation.",
            Places::AncientRuins => "Mysterious stone ruins covered in vines, rumored to be remnants of a forgotten civilization. Puzzles and hidden entrances await discovery.",
            Places::MysticalLake => "An eerily calm and crystal-clear lake that allegedly shows visions of the past or future if gazed upon with sincere intent.",
            Places::EchoingCaves => "A series of dark, winding caves known for their unique acoustics, allowing every sound to repeat and alter over time. Ideal for treasure hunts or reflective thoughts",
            Places::EnchantedForest => "A dense, fog-covered forest where the landscape shifts subtly, leading travelers to question reality. Be wary of paths that lead to nowhere and fairy creatures watching from the shadows.",
            Places::SunsetCliffs => "Steep cliffs offering dramatic ocean views where migratory birds nest. The perfect location for evening reflections as the sun dips below the horizon.",
            Places::ForgottenAppleOrchard => "A serene, abandoned orchard with twisted, gnarled trees bearing a few untouched apples. It radiates a faint yet sweet scent in the breeze.",
            Places::WishingWell => "A centuries-old well where locals toss coins to make wishes. They say the well possesses the magic to grant heartfelt desires under a new moon.",
            Places::TinklingStream => "A babbling brook with smooth stones perfect for skipping. Surrounding wildflowers and soft grasses create an ideal pastime haven for bonding with your pet.",
            Places::CrimsonCanyon => "A breathtaking canyon with deep red rock formations. The sun casts shadows that morph into animal shapes, and legends speak of hidden petroglyphs left by ancient travelers."

        }
    }
}

impl fmt::Display for Places {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}\n{}", self.name(), self.description())
    }
}

impl Distribution<Places> for Standard {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Places {
        match rng.random_range(0..9) {
            0 => Places::WhisperingWaterfall,
            1 => Places::StarlitMeadow,
            2 => Places::AncientRuins,
            3 => Places::MysticalLake,
            4 => Places::EchoingCaves,
            5 => Places::EnchantedForest,
            6 => Places::SunsetCliffs,
            7 => Places::ForgottenAppleOrchard,
            8 => Places::WishingWell,
            9 => Places::TinklingStream,
            _ => Places::CrimsonCanyon,
        }
    }
}



// 2. **Chiming Forest**
// - A forest where the wind whistles through the trees, creating a symphony of natural chimes. Rare birds can be spotted if one listens carefully and follows the melody.
//
// 3. **Floating Islets**
// - A series of small, lush islands that drift gently along a serene river. Accessed only by a wooden raft, they offer isolation and a haven for shy wildlife.
//
// 4. **Glimmering Marshes**
// - Wetlands filled with translucent creatures and bioluminescent flora. Navigating these can reveal ancient artifacts sunk in the mire.
//
// 5. **Stormwatch Plateau**
// - A high, flat spire overlooking expansive valleys. From here, watch the dramatic approach of distant storms, their lightning painting the sky.
//
// 6. **Whispering Canyon**
// - Known for its softly rustling winds that carry distant conversations. It’s said that if you sit quietly, you might hear your pet's thoughts reflected back.
//
// 7. **Cobweb Cove**
// - A hidden cove with silken cobwebs strung between the rocks, glistening with dew. Elders say unusual treasures from shipwrecks can be found on its shores.
//
// 8. **Serpent's Pass**
// - A narrow path carved through twisting rocks, resembling a snake slithering through the mountains. It’s a natural maze with surprises hidden along its curves.
//
// 9. **Radiant Oasis**
// - A desert sanctuary with an unexpected pool, surrounded by date palms. At dawn and dusk, its waters shimmer with colors unseen elsewhere.
//
// 10. **Crystal Caverns**
// - Underground chambers lined with giant crystals. Their light play creates a dazzling effect, and the caverns are said to possess healing properties.