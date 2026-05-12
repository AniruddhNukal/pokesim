enum Element {
    Normal,
    Fire,
    Water,
    Grass,
    Electric,
    Ice,
    Fighting,
    Poison,
    Ground,
    Flying,
    Psychic,
    Bug,
    Rock,
    Ghost,
    Dragon,
    Dark,
    Steel,
    Fairy,
    Empty,
}

enum Efficacy {
    Immune,
    QuadResisted,
    Resisted,
    Normal,
    Effective,
    SuperEffective,
}

impl Element {
    fn efficacy(&self, other: Element) -> Efficacy {
        match self {
            Element::Normal => other.normal_efficacy(),
            Element::Fire => other.fire_efficacy(),
            Element::Water => other.water_efficacy(),
            Element::Grass => other.grass_efficacy(),
            Element::Electric => other.electric_efficacy(),
            Element::Ice => other.ice_efficacy(),
            Element::Fighting => other.fighting_efficacy(),
            Element::Poison => other.poison_efficacy(),
            Element::Ground => other.ground_efficacy(),
            Element::Flying => other.flying_efficacy(),
            Element::Psychic => other.psychic_efficacy(),
            Element::Bug => other.bug_efficacy(),
            Element::Rock => other.rock_efficacy(),
            Element::Ghost => other.ghost_efficacy(),
            Element::Dragon => other.dragon_efficacy(),
            Element::Dark => other.dark_efficacy(),
            Element::Steel => other.steel_efficacy(),
            Element::Fairy => other.fairy_efficacy(),
        }
    }

    fn normal_efficacy(&self) -> Efficacy {
        match self {
            Element::Rock || Element::Steel => Efficacy::Resisted,
            Element::Ghost => Efficacy::Immune,
            _ => Efficacy::Normal,
        }
    }

    fn fire_efficacy(&self) -> Efficacy {
        match self {
            Element::Fire || Element::Water || Element::Rock || Element::Dragon => Efficacy::Resisted,
            Element::Grass || Element::Ice || Element::Bug || Element::Steel => Efficacy::Effective,
            _ => Efficacy::Normal,
        }
    }
    
    fn water_efficacy(&self) -> Efficacy {
        match self {
            Element::Water || Element::Grass || Element::Dragon => Efficacy::Resisted,
            Element::Fire || Element::Ground || Element::Rock => Efficacy::Effective,
            _ => Efficacy::Normal,
        }
    }

    fn grass_efficacy(&self) -> Efficacy {
        match self {
            Element::Fire || Element::Grass || Element::Poison || Element::Flying || Element::Bug || Element::Dragon => Efficacy::Resisted,
            Element::Water || Element::Ground || Element::Rock => Efficacy::Effective,
            _ => Efficacy::Normal,
        }
    }

    fn electric_efficacy(&self) -> Efficacy {
        match self {
            Element::Grass || Element::Electric || Element::Dragon => Efficacy::Resisted,
            Element::Water || Element::Flying => Efficacy::Effective,
            Element::Ground => Efficacy::Immune,
            _ => Efficacy::Normal,
        }
    }

    fn ice_efficacy(&self) -> Efficacy {
        match self {
            Element::Fire || Element::Water || Element::Ice || Element::Steel => Efficacy::Resisted,
            Element::Grass || Element::Ground || Element::Flying || Element::Dragon => Efficacy::Effective,
            _ => Efficacy::Normal,
        }
    }

    fn fighting_efficacy(&self) -> Efficacy {
        match self {
            Element::Poison || Element::Flying || Element::Psychic || Element::Bug || Element::Fairy => Efficacy::Resisted,
            Element::Normal || Element::Ice || Element::Rock || Element::Dark || Element::Steel => Efficacy::Effective,
            Element::Ghost => Efficacy::Immune,
            _ => Efficacy::Normal,
        }
    }

    fn poison_efficacy(&self) -> Efficacy {
        match self {
            Element::Poison || Element::Ground || Element::Rock || Element::Ghost => Efficacy::Resisted,
            Element::Grass || Element::Fairy => Efficacy::Effective,
            Element::Steel => Efficacy::Immune,
            _ => Efficacy::Normal,
        }
    }

    fn ground_efficacy(&self) -> Efficacy {
        match self {
            Element::Grass || Element::Bug => Efficacy::Resisted,
            Element::Fire || Element::Electric || Element::Poison || Element::Rock || Element::Steel => Efficacy::Effective,
            Element::Flying => Efficacy::Immune,
            _ => Efficacy::Normal,
        }
    }

    fn flying_efficacy(&self) -> Efficacy {
        match self {
            Element::Electric || Element::Rock || Element::Steel => Efficacy::Resisted,
            Element::Grass || Element::Fighting || Element::Bug => Efficacy::Effective,
            _ => Efficacy::Normal,
        }
    }

    fn psychic_efficacy(&self) -> Efficacy {
        match self {
            Element::Psychic || Element::Steel => Efficacy::Resisted,
            Element::Fighting || Element::Poison => Efficacy::Effective,
            Element::Dark => Efficacy::Immune,
            _ => Efficacy::Normal,
        }
    }

    fn bug_efficacy(&self) -> Efficacy {
        match self {
            Element::Fire || Element::Fighting || Element::Poison || Element::Flying || Element::Ghost || Element::Steel || Element::Fairy => Efficacy::Resisted,
            Element::Grass || Element::Psychic || Element::Dark => Efficacy::Effective,
            _ => Efficacy::Normal,
        }
    }

    fn rock_efficacy(&self) -> Efficacy {
        match self {
            Element::Fighting || Element::Ground || Element::Steel => Efficacy::Resisted,
            Element::Fire || Element::Ice || Element::Flying || Element::Bug => Efficacy::Effective,
            _ => Efficacy::Normal,
        }
    }

    fn ghost_efficacy(&self) -> Efficacy {
        match self {
            Element::Dark => Efficacy::Resisted,
            Element::Psychic || Element::Ghost => Efficacy::Effective,
            Element::Normal => Efficacy::Immune,
            _ => Efficacy::Normal,
        }
    }

    fn dragon_efficacy(&self) -> Efficacy {
        match self {
            Element::Steel => Efficacy::Resisted,
            Element::Dragon => Efficacy::Effective,
            Element::Fairy => Efficacy::Immune,
            _ => Efficacy::Normal,
        }
    }

    fn dark_efficacy(&self) -> Efficacy {
        match self {
            Element::Fighting || Element::Dark || Element::Fairy => Efficacy::Resisted,
            Element::Psychic || Element::Ghost => Efficacy::Effective,
            _ => Efficacy::Normal,
        }
    }

    fn steel_efficacy(&self) -> Efficacy {
        match self {
            Element::Fire || Element::Water || Element::Electric || Element::Steel => Efficacy::Resisted,
            Element::Ice || Element::Rock || Element::Fairy => Efficacy::Effective,
            _ => Efficacy::Normal,
        }
    }

    fn fairy_efficacy(&self) -> Efficacy {
        match self {
            Element::Fire || Element::Poison || Element::Steel => Efficacy::Resisted,
            Element::Fighting || Element::Dragon || Element::Dark => Efficacy::Effective,
            _ => Efficacy::Normal,
        }
    }
}
