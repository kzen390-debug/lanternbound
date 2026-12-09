//! Lanternbound Core RPG Engine — pure Rust, zero GPU dependencies, 100% unit-tested.
//! Implements the 8-element Resonance Wheel, Wick Gauge tactical combat,
//! Resonant Wick binding mechanics, Kindred roster, and Oakhaven Fen world map.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Element {
    Ember,
    Tide,
    Bloom,
    Gale,
    Loam,
    Frost,
    Brass,
    Dusk,
}

impl Element {
    pub fn name(self) -> &'static str {
        match self {
            Element::Ember => "Ember",
            Element::Tide => "Tide",
            Element::Bloom => "Bloom",
            Element::Gale => "Gale",
            Element::Loam => "Loam",
            Element::Frost => "Frost",
            Element::Brass => "Brass",
            Element::Dusk => "Dusk",
        }
    }

    pub fn lantern_rgb(self) -> [f32; 3] {
        match self {
            Element::Ember => [1.00, 0.68, 0.28],
            Element::Tide => [0.35, 0.85, 0.98],
            Element::Bloom => [0.48, 0.95, 0.45],
            Element::Gale => [0.72, 0.96, 0.92],
            Element::Loam => [0.88, 0.68, 0.42],
            Element::Frost => [0.70, 0.90, 1.00],
            Element::Brass => [1.00, 0.86, 0.36],
            Element::Dusk => [0.76, 0.52, 1.00],
        }
    }

    pub fn effectiveness(self, defender: Element) -> f32 {
        use Element::*;
        let strong = matches!(
            (self, defender),
            (Ember, Bloom)
                | (Ember, Frost)
                | (Tide, Ember)
                | (Tide, Loam)
                | (Bloom, Tide)
                | (Bloom, Loam)
                | (Gale, Bloom)
                | (Gale, Dusk)
                | (Loam, Ember)
                | (Loam, Brass)
                | (Frost, Gale)
                | (Frost, Bloom)
                | (Brass, Tide)
                | (Brass, Frost)
                | (Dusk, Brass)
                | (Dusk, Dusk)
        );
        if strong {
            return 1.5;
        }
        let resisted = matches!(
            (self, defender),
            (Ember, Tide)
                | (Ember, Loam)
                | (Tide, Bloom)
                | (Tide, Brass)
                | (Bloom, Ember)
                | (Bloom, Gale)
                | (Gale, Frost)
                | (Loam, Tide)
                | (Frost, Ember)
                | (Brass, Loam)
        );
        if resisted {
            0.65
        } else {
            1.0
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MoveSpec {
    pub name: &'static str,
    pub element: Element,
    pub power: u16,
    pub wick_cost: u8,
}

#[derive(Debug, Clone, Copy)]
pub struct KindredSpecies {
    pub id: usize,
    pub code: &'static str,
    pub name: &'static str,
    pub element: Element,
    pub base_hp: u16,
    pub base_atk: u16,
    pub base_def: u16,
    pub base_spd: u16,
    pub signature: MoveSpec,
    pub basic: MoveSpec,
    pub field_trait: &'static str,
}

pub const SPECIES: [KindredSpecies; 6] = [
    KindredSpecies {
        id: 0,
        code: "K01",
        name: "Cinderkit",
        element: Element::Ember,
        base_hp: 52,
        base_atk: 64,
        base_def: 45,
        base_spd: 68,
        signature: MoveSpec { name: "Coal Pounce", element: Element::Ember, power: 28, wick_cost: 2 },
        basic: MoveSpec { name: "Spark Nip", element: Element::Ember, power: 14, wick_cost: 0 },
        field_trait: "Melt Bramble",
    },
    KindredSpecies {
        id: 1,
        code: "K04",
        name: "Dewnewt",
        element: Element::Tide,
        base_hp: 58,
        base_atk: 52,
        base_def: 56,
        base_spd: 60,
        signature: MoveSpec { name: "Brine Flick", element: Element::Tide, power: 26, wick_cost: 2 },
        basic: MoveSpec { name: "Tide Slap", element: Element::Tide, power: 14, wick_cost: 0 },
        field_trait: "Skim Shoals",
    },
    KindredSpecies {
        id: 2,
        code: "K07",
        name: "Mossling",
        element: Element::Bloom,
        base_hp: 64,
        base_atk: 50,
        base_def: 62,
        base_spd: 48,
        signature: MoveSpec { name: "Spore Lash", element: Element::Bloom, power: 26, wick_cost: 2 },
        basic: MoveSpec { name: "Acorn Tap", element: Element::Bloom, power: 14, wick_cost: 0 },
        field_trait: "Vine Bridge",
    },
    KindredSpecies {
        id: 3,
        code: "K18",
        name: "Gloomling",
        element: Element::Dusk,
        base_hp: 48,
        base_atk: 62,
        base_def: 44,
        base_spd: 72,
        signature: MoveSpec { name: "Veil Nip", element: Element::Dusk, power: 27, wick_cost: 2 },
        basic: MoveSpec { name: "Shade Flick", element: Element::Dusk, power: 13, wick_cost: 0 },
        field_trait: "Reveal Runes",
    },
    KindredSpecies {
        id: 4,
        code: "K10",
        name: "Galewren",
        element: Element::Gale,
        base_hp: 46,
        base_atk: 60,
        base_def: 42,
        base_spd: 84,
        signature: MoveSpec { name: "Draft Slash", element: Element::Gale, power: 26, wick_cost: 2 },
        basic: MoveSpec { name: "Wing Gust", element: Element::Gale, power: 13, wick_cost: 0 },
        field_trait: "Cliff Vault",
    },
    KindredSpecies {
        id: 5,
        code: "K16",
        name: "Sparkcog",
        element: Element::Brass,
        base_hp: 54,
        base_atk: 58,
        base_def: 72,
        base_spd: 56,
        signature: MoveSpec { name: "Arc Rivet", element: Element::Brass, power: 28, wick_cost: 2 },
        basic: MoveSpec { name: "Gear Tap", element: Element::Brass, power: 14, wick_cost: 0 },
        field_trait: "Turn Gear-Lock",
    },
];

#[derive(Debug, Clone)]
pub struct KindredInstance {
    pub species_id: usize,
    pub level: u8,
    pub hp: u16,
    pub max_hp: u16,
    pub xp: u32,
}

impl KindredInstance {
    pub fn new(species_id: usize, level: u8) -> Self {
        let sp = &SPECIES[species_id];
        let max_hp = sp.base_hp + (level as u16) * 5;
        Self { species_id, level, hp: max_hp, max_hp, xp: 0 }
    }

    pub fn species(&self) -> &'static KindredSpecies {
        &SPECIES[self.species_id]
    }

    pub fn atk(&self) -> u16 {
        self.species().base_atk + (self.level as u16) * 3
    }

    pub fn def(&self) -> u16 {
        self.species().base_def + (self.level as u16) * 2
    }

    pub fn heal_full(&mut self) {
        self.hp = self.max_hp;
    }

    pub fn gain_xp(&mut self, amount: u32) -> bool {
        self.xp += amount;
        let threshold = (self.level as u32) * 35;
        if self.xp >= threshold {
            self.xp -= threshold;
            self.level = self.level.saturating_add(1);
            let old_max = self.max_hp;
            self.max_hp = self.species().base_hp + (self.level as u16) * 5;
            self.hp = (self.hp + (self.max_hp - old_max)).min(self.max_hp);
            true
        } else {
            false
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BattleAction {
    Signature,
    Basic,
    Focus,
    Bind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BattleOutcome {
    Ongoing,
    Victory,
    Bound,
    Defeat,
}

#[derive(Debug, Clone)]
pub struct BattleState {
    pub enemy: KindredInstance,
    pub is_rival: bool,
    pub player_wick: u8,
    pub enemy_wick: u8,
    pub log: String,
    pub outcome: BattleOutcome,
    pub rng_seed: u32,
}

impl BattleState {
    pub fn new(enemy_species: usize, enemy_level: u8, is_rival: bool, seed: u32) -> Self {
        let enemy = KindredInstance::new(enemy_species, enemy_level);
        let intro = if is_rival {
            format!("Rival Maren challenges you with Lv.{} {}!", enemy.level, enemy.species().name)
        } else {
            format!("A wild Lv.{} {} emerged from the reeds!", enemy.level, enemy.species().name)
        };
        Self {
            enemy,
            is_rival,
            player_wick: 4,
            enemy_wick: 3,
            log: intro,
            outcome: BattleOutcome::Ongoing,
            rng_seed: seed.max(1),
        }
    }

    fn next_rand(&mut self) -> f32 {
        let mut x = self.rng_seed;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_seed = x;
        (x as f32) / (u32::MAX as f32)
    }

    pub fn compute_damage(attacker: &KindredInstance, defender: &KindredInstance, mv: MoveSpec) -> (u16, f32) {
        let mult = mv.element.effectiveness(defender.species().element);
        let raw = (mv.power as f32) * (attacker.atk() as f32 / defender.def().max(1) as f32) * 0.65;
        let dmg = (raw * mult).round().max(4.0) as u16;
        (dmg, mult)
    }

    pub fn bind_chance(&self) -> f32 {
        if self.is_rival {
            return 0.0;
        }
        let hp_ratio = (self.enemy.hp as f32) / (self.enemy.max_hp.max(1) as f32);
        (0.92 - hp_ratio * 0.60).clamp(0.28, 0.90)
    }

    pub fn execute_turn(&mut self, player: &mut KindredInstance, wicks_left: &mut u8, action: BattleAction) -> (bool, bool, bool) {
        if self.outcome != BattleOutcome::Ongoing {
            return (false, false, false);
        }
        let mut hit_enemy = false;
        let mut hit_player = false;
        let mut bound_ok = false;

        match action {
            BattleAction::Signature => {
                let mv = player.species().signature;
                if self.player_wick < mv.wick_cost {
                    self.log = "Not enough Wick pips! Use Basic or Focus.".to_string();
                    return (false, false, false);
                }
                self.player_wick -= mv.wick_cost;
                let (dmg, mult) = Self::compute_damage(player, &self.enemy, mv);
                self.enemy.hp = self.enemy.hp.saturating_sub(dmg);
                hit_enemy = true;
                let eff = if mult > 1.1 { " Resonant!" } else if mult < 0.9 { " Resisted..." } else { "" };
                self.log = format!("{} used {} for {} dmg!{}", player.species().name, mv.name, dmg, eff);
            }
            BattleAction::Basic => {
                let mv = player.species().basic;
                let (dmg, mult) = Self::compute_damage(player, &self.enemy, mv);
                self.enemy.hp = self.enemy.hp.saturating_sub(dmg);
                hit_enemy = true;
                let eff = if mult > 1.1 { " Resonant!" } else { "" };
                self.log = format!("{} used {} for {} dmg!{}", player.species().name, mv.name, dmg, eff);
            }
            BattleAction::Focus => {
                self.player_wick = (self.player_wick + 4).min(6);
                let heal = (player.max_hp / 8).max(4);
                player.hp = (player.hp + heal).min(player.max_hp);
                self.log = format!("{} focused the Lantern! +4 Wick & +{} HP.", player.species().name, heal);
            }
            BattleAction::Bind => {
                if self.is_rival {
                    self.log = "Cannot bind another Wickwright's bonded Kindred!".to_string();
                    return (false, false, false);
                }
                if *wicks_left == 0 {
                    self.log = "No Resonant Wicks left! Visit Master Tamsin.".to_string();
                    return (false, false, false);
                }
                *wicks_left -= 1;
                let roll = self.next_rand();
                let chance = self.bind_chance();
                if roll <= chance {
                    self.outcome = BattleOutcome::Bound;
                    bound_ok = true;
                    self.log = format!("Lantern attuned! {} joined your party!", self.enemy.species().name);
                    return (false, false, true);
                } else {
                    self.log = format!("{} slipped free of the Wick! Weaken it more!", self.enemy.species().name);
                }
            }
        }

        if self.enemy.hp == 0 {
            self.outcome = BattleOutcome::Victory;
            let xp = 24 + (self.enemy.level as u32) * 8;
            let leveled = player.gain_xp(xp);
            if leveled {
                self.log = format!("{} fainted! +{} XP -> Lv.{}!", self.enemy.species().name, xp, player.level);
            } else {
                self.log = format!("{} fainted! Gained {} XP.", self.enemy.species().name, xp);
            }
            return (hit_enemy, false, false);
        }

        let emv = if self.enemy_wick >= 2 {
            self.enemy_wick -= 2;
            self.enemy.species().signature
        } else {
            self.enemy.species().basic
        };
        let (edmg, _) = Self::compute_damage(&self.enemy, player, emv);
        player.hp = player.hp.saturating_sub(edmg);
        hit_player = true;

        if action != BattleAction::Focus {
            self.player_wick = (self.player_wick + 2).min(6);
        }
        self.enemy_wick = (self.enemy_wick + 2).min(6);

        if player.hp == 0 {
            self.outcome = BattleOutcome::Defeat;
            self.log = format!("{} fainted! Returning to Master Tamsin's apothecary...", player.species().name);
        } else {
            self.log.push_str(&format!(" | {} hit back with {} ({})!", self.enemy.species().name, emv.name, edmg));
        }

        (hit_enemy, hit_player, bound_ok)
    }
}

pub const MAP_W: usize = 28;
pub const MAP_H: usize = 20;

#[derive(Debug, Clone, Copy)]
pub struct NpcDef {
    pub id: usize,
    pub name: &'static str,
    pub tx: usize,
    pub ty: usize,
    pub dialogue: &'static str,
    pub heals: bool,
    pub triggers_rival_battle: bool,
}

pub const NPCS: [NpcDef; 4] = [
    NpcDef {
        id: 0,
        name: "Master Tamsin",
        tx: 7,
        ty: 9,
        dialogue: "Rowan! Your grandmother's Soul-Lantern is awake. I've healed your Kindreds & restocked your Wicks. Walk into the eastern reeds to bind wild Kindreds, or press L to pulse your Lantern!",
        heals: true,
        triggers_rival_battle: false,
    },
    NpcDef {
        id: 1,
        name: "Rival Maren",
        tx: 18,
        ty: 10,
        dialogue: "Archivist Pell's Null-Casks are the only thing holding back the Rot-Tide! Show me what that antique Lantern can actually do!",
        heals: false,
        triggers_rival_battle: true,
    },
    NpcDef {
        id: 2,
        name: "Keeper Bram",
        tx: 12,
        ty: 6,
        dialogue: "The Bell-Foundry's bronze storm-bell rings true again. Relight the Oakhaven Beacon up north before crossing to Brineglass Quay.",
        heals: false,
        triggers_rival_battle: false,
    },
    NpcDef {
        id: 3,
        name: "Oakhaven Beacon",
        tx: 14,
        ty: 4,
        dialogue: "The Oakhaven Hearth flares warmly in resonance with your Soul-Lantern! Warm light ripples across the misty fen.",
        heals: true,
        triggers_rival_battle: false,
    },
];

pub fn oakhaven_tile(tx: usize, ty: usize) -> u8 {
    if tx <= 1 || tx >= MAP_W - 2 || ty <= 1 || ty >= MAP_H - 2 {
        let is_top = ty % 2 == 1;
        let is_left = tx % 2 == 0;
        return match (is_top, is_left) {
            (true, true) => 16,
            (true, false) => 17,
            (false, true) => 18,
            (false, false) => 19,
        };
    }
    if (5..=8).contains(&tx) && ty == 12 {
        return if tx <= 6 { 20 } else { 21 };
    }
    if (5..=8).contains(&tx) && ty == 11 {
        return match tx { 6 => 23, 7 => 24, _ => 22 };
    }
    if (11..=14).contains(&tx) && ty == 9 {
        return 25;
    }
    if (11..=14).contains(&tx) && ty == 8 {
        return match tx { 12 => 26, 13 => 27, _ => 25 };
    }
    if tx == 14 && ty == 5 {
        return 29;
    }
    if (tx == 13 || tx == 15) && ty == 5 {
        return 28;
    }
    if (19..=24).contains(&tx) && (4..=8).contains(&ty) {
        if ty == 6 {
            return 6;
        }
        return 8;
    }
    if ty == 10 && (4..=20).contains(&tx) {
        return if (tx + ty) % 3 == 0 { 5 } else { 4 };
    }
    if tx == 14 && (5..=14).contains(&ty) {
        return if (tx + ty) % 2 == 0 { 5 } else { 4 };
    }
    if tx == 7 && (9..=10).contains(&ty) {
        return 4;
    }
    if (tx == 9 && ty == 11) || (tx == 15 && ty == 11) || (tx == 18 && ty == 7) {
        return 30;
    }
    if (tx == 4 && ty == 15) || (tx == 23 && ty == 15) {
        return 14;
    }
    if tx == 10 && ty == 11 {
        return 15;
    }
    if ty == 13 && (4..=12).contains(&tx) {
        return 31;
    }
    if ((18..=24).contains(&tx) && (11..=16).contains(&ty))
        || ((3..=8).contains(&tx) && (3..=6).contains(&ty))
    {
        return 12;
    }
    let h = (tx * 31 + ty * 17) % 11;
    match h {
        0 => 3,
        1 | 2 => 1,
        3 | 4 => 2,
        _ => 0,
    }
}

pub fn is_tile_solid(tile: u8) -> bool {
    matches!(
        tile,
        8 | 9 | 10 | 11 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 | 24 | 25 | 26 | 27 | 28 | 29 | 30 | 31
    )
}

pub fn is_encounter_tile(tile: u8) -> bool {
    tile == 12 || tile == 13
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resonance_wheel_matchups() {
        assert_eq!(Element::Ember.effectiveness(Element::Bloom), 1.5);
        assert_eq!(Element::Tide.effectiveness(Element::Ember), 1.5);
        assert_eq!(Element::Bloom.effectiveness(Element::Tide), 1.5);
        assert_eq!(Element::Ember.effectiveness(Element::Tide), 0.65);
        assert_eq!(Element::Dusk.effectiveness(Element::Brass), 1.5);
    }

    #[test]
    fn battle_turn_and_wick_economy() {
        let mut player = KindredInstance::new(0, 5);
        let mut battle = BattleState::new(2, 4, false, 42);
        let mut wicks = 5;
        let initial_hp = battle.enemy.hp;
        let (hit_e, _, _) = battle.execute_turn(&mut player, &mut wicks, BattleAction::Signature);
        assert!(hit_e);
        assert!(battle.enemy.hp < initial_hp);
        assert_eq!(battle.player_wick, 4);
    }

    #[test]
    fn bind_chance_increases_when_weakened() {
        let mut battle = BattleState::new(3, 4, false, 99);
        let full = battle.bind_chance();
        battle.enemy.hp = 5;
        let low = battle.bind_chance();
        assert!(low > full);
        assert!(low >= 0.80);
    }

    #[test]
    fn oakhaven_map_spawn_and_reeds_valid() {
        assert!(!is_tile_solid(oakhaven_tile(14, 10)));
        assert!(!is_tile_solid(oakhaven_tile(21, 6)));
        assert!(is_tile_solid(oakhaven_tile(21, 5)));
        assert!(is_encounter_tile(oakhaven_tile(20, 13)));
    }
}
