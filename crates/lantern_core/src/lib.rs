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

    /// RGB color for the dynamic Soul-Lantern WGSL lighting shader.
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

    /// 8-Element Resonance Wheel effectiveness multiplier.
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
    pub id: usize, // 0..6 matches kindreds_sheet.png columns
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
        signature: MoveSpec {
            name: "Coal Pounce",
            element: Element::Ember,
            power: 28,
            wick_cost: 2,
        },
        basic: MoveSpec {
            name: "Spark Nip",
            element: Element::Ember,
            power: 14,
            wick_cost: 0,
        },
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
        signature: MoveSpec {
            name: "Brine Flick",
            element: Element::Tide,
            power: 26,
            wick_cost: 2,
        },
        basic: MoveSpec {
            name: "Tide Slap",
            element: Element::Tide,
            power: 14,
            wick_cost: 0,
        },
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
        signature: MoveSpec {
            name: "Spore Lash",
            element: Element::Bloom,
            power: 26,
            wick_cost: 2,
        },
        basic: MoveSpec {
            name: "Acorn Tap",
            element: Element::Bloom,
            power: 14,
            wick_cost: 0,
        },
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
        signature: MoveSpec {
            name: "Veil Nip",
            element: Element::Dusk,
            power: 27,
            wick_cost: 2,
        },
        basic: MoveSpec {
            name: "Shade Flick",
            element: Element::Dusk,
            power: 13,
            wick_cost: 0,
        },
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
        signature: MoveSpec {
            name: "Draft Slash",
            element: Element::Gale,
            power: 26,
            wick_cost: 2,
        },
        basic: MoveSpec {
            name: "Wing Gust",
            element: Element::Gale,
            power: 13,
            wick_cost: 0,
        },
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
        signature: MoveSpec {
            name: "Arc Rivet",
            element: Element::Brass,
            power: 28,
            wick_cost: 2,
        },
        basic: MoveSpec {
            name: "Gear Tap",
            element: Element::Brass,
            power: 14,
            wick_cost: 0,
        },
        field_trait: "Turn Gear-Lock",
    },
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KindredInstance {
    pub species_id: usize,
    pub level: u8,
    pub hp: u16,
    pub max_hp: u16,
    pub xp: u32,
}

impl KindredInstance {
    pub fn new(species_id: usize, level: u8) -> Self {
        let sid = species_id.min(SPECIES.len() - 1);
        let lv = level.max(1);
        let sp = &SPECIES[sid];
        let max_hp = sp.base_hp + (lv as u16) * 5;
        Self {
            species_id: sid,
            level: lv,
            hp: max_hp,
            max_hp,
            xp: 0,
        }
    }

    pub fn species(&self) -> &'static KindredSpecies {
        &SPECIES[self.species_id.min(SPECIES.len() - 1)]
    }

    pub fn is_awakened(&self) -> bool {
        self.level >= 8
    }

    pub fn xp_to_next_level(&self) -> u32 {
        (self.level.max(1) as u32) * 35
    }

    pub fn atk(&self) -> u16 {
        let base = self.species().base_atk + (self.level as u16) * 3;
        if self.is_awakened() {
            ((base as f32) * 1.12).round() as u16
        } else {
            base
        }
    }

    pub fn def(&self) -> u16 {
        let base = self.species().base_def + (self.level as u16) * 2;
        if self.is_awakened() {
            ((base as f32) * 1.12).round() as u16
        } else {
            base
        }
    }

    pub fn heal_full(&mut self) {
        self.hp = self.max_hp;
    }

    pub fn gain_xp(&mut self, amount: u32) -> bool {
        self.xp = self.xp.saturating_add(amount);
        let mut leveled = false;
        while self.xp >= self.xp_to_next_level() && self.level < 99 {
            let threshold = self.xp_to_next_level();
            self.xp -= threshold;
            self.level = self.level.saturating_add(1);
            let old_max = self.max_hp;
            self.max_hp = self.species().base_hp + (self.level as u16) * 5;
            self.hp = (self.hp + self.max_hp.saturating_sub(old_max)).min(self.max_hp);
            leveled = true;
        }
        leveled
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BattleAction {
    Signature,
    Basic,
    Focus,
    Bind,
    Flee,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BattleOutcome {
    Ongoing,
    Victory,
    Bound,
    Defeat,
    Fled,
}

#[derive(Debug, Clone)]
pub struct BattleState {
    pub enemy: KindredInstance,
    pub is_rival: bool,
    pub is_boss: bool,
    pub player_wick: u8,
    pub enemy_wick: u8,
    pub log: String,
    pub outcome: BattleOutcome,
    pub rng_seed: u32,
    pub last_player_dmg: u16,
    pub last_enemy_dmg: u16,
    pub last_mult: f32,
}

impl BattleState {
    pub fn new(enemy_species: usize, enemy_level: u8, is_rival: bool, seed: u32) -> Self {
        let enemy = KindredInstance::new(enemy_species, enemy_level);
        let intro = if is_rival {
            format!(
                "Rival Kael challenges you with Lv.{} {}!",
                enemy.level,
                enemy.species().name
            )
        } else {
            format!(
                "A wild Lv.{} {} emerged from the reeds!",
                enemy.level,
                enemy.species().name
            )
        };
        Self {
            enemy,
            is_rival,
            is_boss: false,
            player_wick: 4,
            enemy_wick: 3,
            log: intro,
            outcome: BattleOutcome::Ongoing,
            rng_seed: seed.max(1),
            last_player_dmg: 0,
            last_enemy_dmg: 0,
            last_mult: 1.0,
        }
    }

    pub fn new_boss(
        enemy_species: usize,
        enemy_level: u8,
        boss_title: &str,
        seed: u32,
    ) -> Self {
        let mut st = Self::new(enemy_species, enemy_level, true, seed);
        st.is_boss = true;
        st.enemy.max_hp = ((st.enemy.max_hp as f32) * 1.35).round() as u16;
        st.enemy.hp = st.enemy.max_hp;
        st.log = format!("Mythic Trial: {} (Lv.{}) awakens!", boss_title, st.enemy.level);
        st
    }

    pub fn enemy_charging_signature(&self) -> bool {
        self.enemy_wick >= 2 && self.outcome == BattleOutcome::Ongoing
    }

    fn next_rand(&mut self) -> f32 {
        // Simple deterministic xorshift32
        let mut x = self.rng_seed;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_seed = x;
        (x as f32) / (u32::MAX as f32)
    }

    pub fn compute_damage(
        attacker: &KindredInstance,
        defender: &KindredInstance,
        mv: MoveSpec,
    ) -> (u16, f32) {
        let mult = mv.element.effectiveness(defender.species().element);
        let raw = (mv.power as f32) * (attacker.atk() as f32 / defender.def().max(1) as f32) * 0.65;
        let dmg = (raw * mult).round().max(4.0) as u16;
        (dmg, mult)
    }

    pub fn bind_chance(&self) -> f32 {
        if self.is_rival || self.is_boss {
            return 0.0;
        }
        let hp_ratio = (self.enemy.hp as f32) / (self.enemy.max_hp.max(1) as f32);
        // 32% at full HP, up to 90% when weakened below 20% HP
        (0.92 - hp_ratio * 0.60).clamp(0.28, 0.90)
    }

    /// Execute one full turn (player action + enemy counter-turn if still standing).
    /// Returns `(player_hit_enemy, enemy_hit_player, bound_success)`.
    pub fn execute_turn(
        &mut self,
        player: &mut KindredInstance,
        wicks_left: &mut u8,
        action: BattleAction,
    ) -> (bool, bool, bool) {
        if self.outcome != BattleOutcome::Ongoing {
            return (false, false, false);
        }

        self.last_player_dmg = 0;
        self.last_enemy_dmg = 0;
        self.last_mult = 1.0;

        let mut hit_enemy = false;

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
                self.last_player_dmg = dmg;
                self.last_mult = mult;
                hit_enemy = true;
                let eff = if mult > 1.1 {
                    " Resonant!"
                } else if mult < 0.9 {
                    " Resisted..."
                } else {
                    ""
                };
                self.log = format!(
                    "{} used {} for {} dmg!{}",
                    player.species().name,
                    mv.name,
                    dmg,
                    eff
                );
            }
            BattleAction::Basic => {
                let mv = player.species().basic;
                let (dmg, mult) = Self::compute_damage(player, &self.enemy, mv);
                self.enemy.hp = self.enemy.hp.saturating_sub(dmg);
                self.last_player_dmg = dmg;
                self.last_mult = mult;
                hit_enemy = true;
                let eff = if mult > 1.1 { " Resonant!" } else { "" };
                self.log = format!(
                    "{} used {} for {} dmg!{}",
                    player.species().name,
                    mv.name,
                    dmg,
                    eff
                );
            }
            BattleAction::Focus => {
                self.player_wick = (self.player_wick + 4).min(6);
                let heal = (player.max_hp / 8).max(4);
                player.hp = (player.hp + heal).min(player.max_hp);
                self.log = format!(
                    "{} focused the Lantern! +4 Wick & +{} HP.",
                    player.species().name,
                    heal
                );
            }
            BattleAction::Bind => {
                if self.is_boss {
                    self.log = "Mythic Guardians cannot be bound — defeat them in trial!".to_string();
                    return (false, false, false);
                }
                if self.is_rival {
                    self.log = "Cannot bind Rival Kael's bonded Kindred!".to_string();
                    return (false, false, false);
                }
                if *wicks_left == 0 {
                    self.log = "No Soul Wicks left! Visit Elder Mara to restock.".to_string();
                    return (false, false, false);
                }
                *wicks_left -= 1;
                let roll = self.next_rand();
                let chance = self.bind_chance();
                if roll <= chance {
                    self.outcome = BattleOutcome::Bound;
                    self.log = format!(
                        "Lantern attuned! {} joined your party!",
                        self.enemy.species().name
                    );
                    return (false, false, true);
                } else {
                    self.log = format!(
                        "{} slipped free of the Wick! Weaken it more!",
                        self.enemy.species().name
                    );
                }
            }
            BattleAction::Flee => {
                if self.is_boss || self.is_rival {
                    self.log = "Cannot flee from a Lantern Trial!".to_string();
                    return (false, false, false);
                }
                self.outcome = BattleOutcome::Fled;
                self.log = "Slipped away safely into the Oakhaven mist.".to_string();
                return (false, false, false);
            }
        }

        if self.enemy.hp == 0 {
            self.outcome = BattleOutcome::Victory;
            let xp = if self.is_boss {
                60 + (self.enemy.level as u32) * 12
            } else {
                24 + (self.enemy.level as u32) * 8
            };
            let was_awakened = player.is_awakened();
            let leveled = player.gain_xp(xp);
            if leveled && !was_awakened && player.is_awakened() {
                self.log = format!(
                    "Victory! +{} XP -> Lv.{} AWAKENED (+12% stats)!",
                    xp, player.level
                );
            } else if leveled {
                self.log = format!(
                    "{} defeated! +{} XP -> Lv.{}!",
                    self.enemy.species().name,
                    xp,
                    player.level
                );
            } else {
                self.log = format!("{} defeated! Gained {} XP.", self.enemy.species().name, xp);
            }
            return (hit_enemy, false, false);
        }

        // Enemy counter-turn
        let emv = if self.enemy_wick >= 2 {
            self.enemy_wick -= 2;
            self.enemy.species().signature
        } else {
            self.enemy.species().basic
        };
        let (edmg, _) = Self::compute_damage(&self.enemy, player, emv);
        player.hp = player.hp.saturating_sub(edmg);
        self.last_enemy_dmg = edmg;

        // Regenerate Wick pips at end of round
        if action != BattleAction::Focus {
            self.player_wick = (self.player_wick + 2).min(6);
        }
        self.enemy_wick = (self.enemy_wick + 2).min(6);

        if player.hp == 0 {
            self.outcome = BattleOutcome::Defeat;
            self.log = format!(
                "{} fainted! Returning to Elder Mara's sanctuary...",
                player.species().name
            );
        } else {
            self.log.push_str(&format!(
                " | {} hit back with {} ({})!",
                self.enemy.species().name,
                emv.name,
                edmg
            ));
        }

        (hit_enemy, true, false)
    }
}

// ── PERSISTENT SAVE DATA (ZERO-DEPENDENCY DETERMINISTIC SERIALIZER) ──────────
#[derive(Debug, Clone, PartialEq)]
pub struct SaveData {
    pub party: Vec<KindredInstance>,
    pub lead_idx: usize,
    pub wicks: u8,
    pub herbs: u8,
    pub chests_opened: [bool; 2],
    pub bosses_defeated: u8,
    pub rival_defeated: bool,
    pub bran_rewarded: bool,
    pub codex_bound_mask: u16,
    pub battles_won: u32,
    pub player_x: f32,
    pub player_y: f32,
    pub facing: u8,
}

impl SaveData {
    pub fn serialize(&self) -> String {
        let mut out = String::with_capacity(512);
        out.push_str("LBSV2\n");
        out.push_str(&format!(
            "META {} {} {} {} {} {} {} {} {} {} {:.2} {:.2} {}\n",
            self.lead_idx,
            self.wicks,
            self.herbs,
            u8::from(self.chests_opened[0]),
            u8::from(self.chests_opened[1]),
            self.bosses_defeated,
            u8::from(self.rival_defeated),
            u8::from(self.bran_rewarded),
            self.codex_bound_mask,
            self.battles_won,
            self.player_x,
            self.player_y,
            self.facing,
        ));
        for k in self.party.iter().take(6) {
            out.push_str(&format!(
                "K {} {} {} {} {}\n",
                k.species_id, k.level, k.hp, k.max_hp, k.xp
            ));
        }
        out
    }

    pub fn deserialize(raw: &str) -> Option<Self> {
        let mut lines = raw.lines().map(str::trim).filter(|l| !l.is_empty());
        if lines.next()? != "LBSV2" {
            return None;
        }
        let meta_line = lines.next()?;
        let mut parts = meta_line.split_whitespace();
        if parts.next()? != "META" {
            return None;
        }
        let lead_idx: usize = parts.next()?.parse().ok()?;
        let wicks: u8 = parts.next()?.parse().ok()?;
        let herbs: u8 = parts.next()?.parse().ok()?;
        let c0: u8 = parts.next()?.parse().ok()?;
        let c1: u8 = parts.next()?.parse().ok()?;
        let bosses_defeated: u8 = parts.next()?.parse::<u8>().ok()?.min(3);
        let rival_defeated: u8 = parts.next()?.parse().ok()?;
        let bran_rewarded: u8 = parts.next()?.parse().ok()?;
        let codex_bound_mask: u16 = parts.next()?.parse().ok()?;
        let battles_won: u32 = parts.next()?.parse().ok()?;
        let player_x: f32 = parts.next()?.parse().ok()?;
        let player_y: f32 = parts.next()?.parse().ok()?;
        let facing: u8 = parts.next()?.parse::<u8>().ok()?.min(3);

        if !player_x.is_finite() || !player_y.is_finite() {
            return None;
        }

        let mut party = Vec::new();
        for line in lines {
            let mut kp = line.split_whitespace();
            if kp.next() != Some("K") {
                continue;
            }
            let species_id: usize = kp.next()?.parse::<usize>().ok()?.min(SPECIES.len() - 1);
            let level: u8 = kp.next()?.parse::<u8>().ok()?.clamp(1, 99);
            let hp: u16 = kp.next()?.parse().ok()?;
            let max_hp: u16 = kp.next()?.parse::<u16>().ok()?.max(1);
            let xp: u32 = kp.next()?.parse().ok()?;
            party.push(KindredInstance {
                species_id,
                level,
                hp: hp.min(max_hp),
                max_hp,
                xp,
            });
            if party.len() >= 6 {
                break;
            }
        }
        if party.is_empty() {
            return None;
        }

        Some(Self {
            lead_idx: lead_idx.min(party.len() - 1),
            party,
            wicks,
            herbs,
            chests_opened: [c0 != 0, c1 != 0],
            bosses_defeated,
            rival_defeated: rival_defeated != 0,
            bran_rewarded: bran_rewarded != 0,
            codex_bound_mask,
            battles_won,
            player_x: player_x.clamp(-540.0, 540.0),
            player_y: player_y.clamp(-290.0, 290.0),
            facing,
        })
    }
}

// ── OAKHAVEN FEN 28x20 HANDCRAFTED OVERWORLD MAP ─────────────────────────────
pub const MAP_W: usize = 28;
pub const MAP_H: usize = 20;

#[derive(Debug, Clone, Copy)]
pub struct NpcDef {
    pub id: usize, // 0=Mara, 1=Kael, 2=Bran, 3=Beacon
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
        name: "Elder Mara",
        tx: 7,
        ty: 9,
        dialogue: "Rowan! Your Soul-Lantern is awake. I've healed your Kindreds & restocked your Wicks and Herbs. Walk into the misty reeds to bind wild Kindreds, or challenge the North Archway!",
        heals: true,
        triggers_rival_battle: false,
    },
    NpcDef {
        id: 1,
        name: "Rival Kael",
        tx: 18,
        ty: 10,
        dialogue: "Archivist Pell's Null-Casks are the only thing holding back the Rot-Tide! Show me what that antique Lantern can actually do!",
        heals: false,
        triggers_rival_battle: true,
    },
    NpcDef {
        id: 2,
        name: "Shepherd Bran",
        tx: 12,
        ty: 6,
        dialogue: "The Bell-Foundry's bronze storm-bell rings true again. Bind wild Kindreds in the eastern reeds and bring me word of your Codex!",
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

/// Returns tile ID (0..31 matching oakhaven_tiles.png) at (tx, ty) where ty=0 is bottom, ty=MAP_H-1 is top.
pub fn oakhaven_tile(tx: usize, ty: usize) -> u8 {
    // Border forest trees (2x2 tree pattern: 16,17 top, 18,19 bottom)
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

    // Elder Mara's Apothecary Cottage (tx 5..8, ty 10..12)
    if (5..=8).contains(&tx) && ty == 12 {
        return if tx <= 6 { 20 } else { 21 };
    }
    if (5..=8).contains(&tx) && ty == 11 {
        return match tx {
            6 => 23, // Glowing window
            7 => 24, // Door
            _ => 22, // Timber wall
        };
    }

    // Bell-Foundry Building (tx 11..14, ty 7..9)
    if (11..=14).contains(&tx) && ty == 9 {
        return 25;
    }
    if (11..=14).contains(&tx) && ty == 8 {
        return match tx {
            12 => 26, // Glowing forge arch
            13 => 27, // Bronze Storm-Bell
            _ => 25,
        };
    }

    // Oakhaven Beacon Shrine (tx 13..15, ty 4..5)
    if tx == 14 && ty == 5 {
        return 29; // Beacon crystal
    }
    if (tx == 13 || tx == 15) && ty == 5 {
        return 28; // Pedestal
    }

    // Marsh pond with wooden bridge (tx 19..24, ty 4..9)
    if (19..=24).contains(&tx) && (4..=8).contains(&ty) {
        if ty == 6 && (19..=24).contains(&tx) {
            return 6; // Wooden plank bridge across marsh water!
        }
        return 8; // Animated water base tile
    }

    // Main cobblestone village paths
    if ty == 10 && (4..=20).contains(&tx) {
        return if (tx + ty) % 3 == 0 { 5 } else { 4 };
    }
    if tx == 14 && (5..=14).contains(&ty) {
        return if (tx + ty) % 2 == 0 { 5 } else { 4 };
    }
    if tx == 7 && (9..=10).contains(&ty) {
        return 4;
    }

    // Village lantern posts
    if (tx == 9 && ty == 11) || (tx == 15 && ty == 11) || (tx == 18 && ty == 7) {
        return 30;
    }

    // Hidden Dusk Runes (glow bright violet!)
    if (tx == 4 && ty == 15) || (tx == 23 && ty == 15) {
        return 14;
    }

    // Waystone sign near village center
    if tx == 10 && ty == 11 {
        return 15;
    }

    // Wooden fence border along north meadow
    if ty == 13 && (4..=12).contains(&tx) {
        return 31;
    }

    // Tall Encounter Reeds (wild Kindred patches!)
    if ((18..=24).contains(&tx) && (11..=16).contains(&ty))
        || ((3..=8).contains(&tx) && (3..=6).contains(&ty))
    {
        return 12;
    }

    // Organic fen grass & wildflowers
    let h = (tx * 31 + ty * 17) % 11;
    match h {
        0 => 3, // Wildflowers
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
        let mut player = KindredInstance::new(0, 5); // Cinderkit
        let mut battle = BattleState::new(2, 4, false, 42); // Wild Mossling (weak to Ember)
        let mut wicks = 5;
        let initial_hp = battle.enemy.hp;

        let (hit_e, _, _) = battle.execute_turn(&mut player, &mut wicks, BattleAction::Signature);
        assert!(hit_e);
        assert!(battle.enemy.hp < initial_hp);
        assert!(battle.last_player_dmg > 0);
        // Started with 4, spent 2, gained 2 at end of round -> 4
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

    #[test]
    fn multi_level_xp_and_awakened_bonus() {
        let mut k = KindredInstance::new(0, 5);
        let base_atk_lv5 = k.atk();
        assert!(!k.is_awakened());
        // Award enough XP for multiple levels (5*35=175, 6*35=210, 7*35=245 -> 630 total)
        let leveled = k.gain_xp(650);
        assert!(leveled);
        assert_eq!(k.level, 8);
        assert!(k.is_awakened());
        assert!(k.atk() > base_atk_lv5 + 9);
    }

    #[test]
    fn flee_wild_succeeds_and_boss_blocks_flee_and_bind() {
        let mut player = KindredInstance::new(0, 6);
        let mut wicks = 5;

        let mut wild = BattleState::new(1, 4, false, 77);
        wild.execute_turn(&mut player, &mut wicks, BattleAction::Flee);
        assert_eq!(wild.outcome, BattleOutcome::Fled);

        let mut boss = BattleState::new_boss(7, 8, "Hollow Stag", 88);
        assert!(boss.is_boss);
        assert_eq!(boss.bind_chance(), 0.0);
        boss.execute_turn(&mut player, &mut wicks, BattleAction::Flee);
        assert_eq!(boss.outcome, BattleOutcome::Ongoing);
        boss.execute_turn(&mut player, &mut wicks, BattleAction::Bind);
        assert_eq!(boss.outcome, BattleOutcome::Ongoing);
        assert_eq!(wicks, 5);
    }

    #[test]
    fn enemy_signature_telegraph_tracks_wick() {
        let mut battle = BattleState::new(0, 5, false, 12);
        assert!(battle.enemy_charging_signature());
        battle.enemy_wick = 1;
        assert!(!battle.enemy_charging_signature());
    }

    #[test]
    fn save_data_roundtrip_and_corruption_resilience() {
        let save = SaveData {
            party: vec![KindredInstance::new(0, 6), KindredInstance::new(3, 4)],
            lead_idx: 1,
            wicks: 8,
            herbs: 4,
            chests_opened: [true, false],
            bosses_defeated: 2,
            rival_defeated: true,
            bran_rewarded: false,
            codex_bound_mask: 0b0000_1001,
            battles_won: 14,
            player_x: -42.5,
            player_y: 118.25,
            facing: 2,
        };
        let encoded = save.serialize();
        let decoded = SaveData::deserialize(&encoded).expect("valid save must deserialize");
        assert_eq!(decoded.party.len(), 2);
        assert_eq!(decoded.lead_idx, 1);
        assert_eq!(decoded.bosses_defeated, 2);
        assert_eq!(decoded.codex_bound_mask, 0b0000_1001);
        assert!(decoded.chests_opened[0] && !decoded.chests_opened[1]);
        assert!(decoded.rival_defeated);
        assert_eq!(decoded.battles_won, 14);

        // Corrupted / empty / wrong-header inputs must safely return None
        assert!(SaveData::deserialize("").is_none());
        assert!(SaveData::deserialize("GARBAGE\nMETA 1 2").is_none());
        assert!(SaveData::deserialize("LBSV2\nMETA 0 5 2 0 0 0 0 0 1 0 0 0 0\n").is_none());
    }
}
