extern crate rolltable;

use rolltable::RollTable;

#[derive(Debug, RollTable)]
#[dice="d100"]
enum Class {
    #[range="1-7"]
    Barbarian,
    #[range="8-14"]
    Bard,
    #[range="15-29"]
    Cleric,
    #[range="30-36"]
    Druid,
    #[range="37-52"]
    Fighter,
    #[range="53-58"]
    Monk,
    #[range="59-64"]
    Paladin,
    #[range="65-70"]
    Ranger,
    #[range="71-84"]
    Rogue,
    #[range="85-89"]
    Sorcerer,
    #[range="90-94"]
    Warlock,
    #[range="95-100"]
    Wizard,
}

/*
impl Class {
    fn generate() -> Class {
        match roll(1, 100) {
            1..=7 => Barbarian,
            8..=14 => Bard,
            15..=29 => Cleric,
        }
    }
}
*/

fn main() {
    dbg!(Class::generate());
}
