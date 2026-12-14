//! Who a person is: sign, animal, element, passion. Derived deterministically from a
//! seed, so it never needs to be stored separately, but we store it anyway so a
//! future tweak to the tables cannot silently change living people.
//!
//! Adapted from the design document's deterministic generator. Vices, criminal
//! careers and witness records are deliberately NOT here: see docs/DESIGN-PILLARS.md.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Sign { Aries, Taurus, Gemini, Cancer, Leo, Virgo, Libra, Scorpio, Sagittarius, Capricorn, Aquarius, Pisces }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Animal { Rat, Ox, Tiger, Rabbit, Dragon, Snake, Horse, Goat, Monkey, Rooster, Dog, Pig }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Element { Wood, Fire, Earth, Metal, Water }

/// What a person does with free time. Magic and science are ordinary hobbies here.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Passion { Gardening, Stargazing, Music, Swimming, Spellcraft, Tinkering, Baking, Painting }

const SIGNS: [Sign; 12] = [Sign::Capricorn, Sign::Aquarius, Sign::Pisces, Sign::Aries, Sign::Taurus, Sign::Gemini,
    Sign::Cancer, Sign::Leo, Sign::Virgo, Sign::Libra, Sign::Scorpio, Sign::Sagittarius];
const ANIMALS: [Animal; 12] = [Animal::Monkey, Animal::Rooster, Animal::Dog, Animal::Pig, Animal::Rat, Animal::Ox,
    Animal::Tiger, Animal::Rabbit, Animal::Dragon, Animal::Snake, Animal::Horse, Animal::Goat];
const PASSIONS: [Passion; 8] = [Passion::Gardening, Passion::Stargazing, Passion::Music, Passion::Swimming,
    Passion::Spellcraft, Passion::Tinkering, Passion::Baking, Passion::Painting];

/// Multipliers around 1.0. Every one is clamped to 0.6..1.5 after combining so no
/// type is ever a different species of person.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Traits {
    /// How readily they start and enjoy conversation.
    pub sociability: f32,
    /// Earnings rate at work.
    pub work_ethic: f32,
    /// How fast hunger and tiredness build.
    pub need_decay: f32,
    /// How much free time lifts their mood.
    pub joy: f32,
}

impl Traits {
    const ONE: Traits = Traits { sociability: 1.0, work_ethic: 1.0, need_decay: 1.0, joy: 1.0 };
    fn mul(self, o: Traits) -> Traits {
        Traits {
            sociability: self.sociability * o.sociability,
            work_ethic: self.work_ethic * o.work_ethic,
            need_decay: self.need_decay * o.need_decay,
            joy: self.joy * o.joy,
        }
    }
    fn clamped(self) -> Traits {
        let c = |v: f32| v.clamp(0.6, 1.5);
        Traits { sociability: c(self.sociability), work_ethic: c(self.work_ethic), need_decay: c(self.need_decay), joy: c(self.joy) }
    }
}

fn t(sociability: f32, work_ethic: f32, need_decay: f32, joy: f32) -> Traits {
    Traits { sociability, work_ethic, need_decay, joy }
}

impl Sign {
    pub fn traits(self) -> Traits {
        use Sign::*;
        match self {
            Aries => t(1.0, 1.1, 1.1, 1.0), Taurus => t(0.9, 1.1, 1.0, 1.2), Gemini => t(1.3, 0.9, 1.0, 1.0),
            Cancer => t(1.0, 1.0, 0.9, 1.1), Leo => t(1.3, 1.0, 1.0, 1.1), Virgo => t(0.9, 1.3, 0.9, 0.9),
            Libra => t(1.2, 0.9, 1.0, 1.1), Scorpio => t(0.8, 1.2, 1.0, 0.9), Sagittarius => t(1.1, 0.9, 1.1, 1.2),
            Capricorn => t(0.8, 1.3, 0.9, 0.9), Aquarius => t(1.0, 1.0, 1.0, 1.2), Pisces => t(1.0, 0.8, 1.0, 1.3),
        }
    }
    pub fn from_day(day_of_year: u32) -> Sign {
        // Cut-off days (non-leap) for Aries..Pisces starting at day 80 (Mar 21).
        const CUTS: [u32; 12] = [80, 111, 142, 173, 204, 235, 266, 296, 326, 356, 20, 50];
        const ORDER: [Sign; 12] = [Sign::Aries, Sign::Taurus, Sign::Gemini, Sign::Cancer, Sign::Leo, Sign::Virgo,
            Sign::Libra, Sign::Scorpio, Sign::Sagittarius, Sign::Capricorn, Sign::Aquarius, Sign::Pisces];
        let d = day_of_year.clamp(1, 366);
        // Capricorn runs from day 356 through day 19; Aquarius 20..49; Pisces 50..79.
        if d >= 356 || d < 20 { return Sign::Capricorn; }
        if d < 50 { return Sign::Aquarius; }
        if d < 80 { return Sign::Pisces; }
        let mut s = Sign::Aries;
        for (k, &c) in CUTS.iter().enumerate().take(9) {
            if d >= c { s = ORDER[k]; }
        }
        s
    }
}

impl Animal {
    pub fn traits(self) -> Traits {
        use Animal::*;
        match self {
            Rat => t(1.1, 1.0, 1.0, 1.0), Ox => t(0.9, 1.2, 0.95, 1.0), Tiger => t(1.0, 1.0, 1.1, 1.1),
            Rabbit => t(1.1, 0.9, 0.95, 1.1), Dragon => t(1.2, 1.1, 1.05, 1.0), Snake => t(0.9, 1.0, 1.0, 1.0),
            Horse => t(1.1, 1.0, 1.1, 1.1), Goat => t(1.0, 0.9, 0.95, 1.2), Monkey => t(1.2, 1.0, 1.0, 1.1),
            Rooster => t(1.0, 1.2, 1.0, 0.95), Dog => t(1.1, 1.1, 1.0, 1.0), Pig => t(1.0, 0.95, 1.05, 1.2),
        }
    }
    pub fn from_year(year: i32) -> Animal {
        ANIMALS[year.rem_euclid(12) as usize]
    }
}

impl Element {
    pub fn traits(self) -> Traits {
        use Element::*;
        match self {
            Wood => t(1.05, 1.0, 1.0, 1.05), Fire => t(1.1, 1.0, 1.05, 1.0), Earth => t(1.0, 1.05, 0.95, 1.0),
            Metal => t(0.95, 1.1, 1.0, 0.95), Water => t(1.0, 0.95, 1.0, 1.1),
        }
    }
    pub fn from_year(year: i32) -> Element {
        match year.rem_euclid(10) {
            0 | 1 => Element::Metal, 2 | 3 => Element::Water, 4 | 5 => Element::Wood,
            6 | 7 => Element::Fire, _ => Element::Earth,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Persona {
    pub sign: Sign,
    pub animal: Animal,
    pub element: Element,
    pub passion: Passion,
    pub birth_year: i32,
    pub traits: Traits,
}

/// SplitMix64 step, same family the city generator uses.
fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl Persona {
    /// Same (seed, id) always gives the same person.
    pub fn generate(world_seed: u64, id: usize) -> Persona {
        let a = mix(world_seed ^ (id as u64).wrapping_mul(0xD6E8_FEB8_6659_FD93));
        let b = mix(a);
        let c = mix(b);
        let birth_year = 1960 + (a % 45) as i32;
        let day = 1 + (b % 365) as u32;
        let sign = Sign::from_day(day);
        let animal = Animal::from_year(birth_year);
        let element = Element::from_year(birth_year);
        let passion = PASSIONS[(c % PASSIONS.len() as u64) as usize];
        let traits = sign.traits().mul(animal.traits()).mul(element.traits()).mul(Traits::ONE).clamped();
        Persona { sign, animal, element, passion, birth_year, traits }
    }

    pub fn label(&self) -> String {
        format!("{:?}, year of the {:?} ({:?})", self.sign, self.animal, self.element)
    }
}

impl Passion {
    /// Plain-language description used in thoughts and the inspector.
    pub fn verb(self) -> &'static str {
        match self {
            Passion::Gardening => "tending plants",
            Passion::Stargazing => "watching the sky",
            Passion::Music => "playing music",
            Passion::Swimming => "swimming",
            Passion::Spellcraft => "practicing spellwork",
            Passion::Tinkering => "tinkering with a machine",
            Passion::Baking => "baking",
            Passion::Painting => "painting",
        }
    }
}

#[allow(dead_code)]
fn _unused() { let _ = SIGNS; }
