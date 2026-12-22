//! What an attack or a reload was, for the copies on the other screens (#6398;
//! docs/design/coop-anim-sync.md). The host tells its NPCs' on the optional lane
//! `nvf_coop::acts`, beside the attack count their poses carry; every player tells its own
//! swing's attack group and form, beside its state's count.
//!
//! - The host notes each attack and reload `npc_combat` asked for ([`NpcActs::note`]) a
//!   frame after it was asked for: by then `attack_anims` has started it and says which of
//!   its clips in turn a creature began with (`AttackTimes::turns`) [design].
//! - A guest's copy ([`CopyActs`]) plays the attack it was told, once, when it is told or
//!   when the pose counts it, whichever comes first. A count nothing was told of (a host
//!   without the lane, a lost packet) plays a plain attack.

use super::*;
use crate::attack_anims::{Power, SwingPick};
use fnv_combat::melee::NextAttack;
use nvf_coop::acts::{Act, Attack, Swing, What, Who};

/// The attacks and reloads one of the host's NPCs began, counted (wrapping).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct NpcActs {
    pub attacks: u16,
    reloads: u16,
}

impl NpcActs {
    /// Count what `a` begins, and say it as the guests are told. `turn`: which of its clips
    /// in turn a creature's attack began with. A block's reactions are neither attack nor
    /// reload (the pose counts them, `net::npc_block`).
    pub fn note(&mut self, a: &PlayAttack, turn: Option<u8>) -> Option<Act> {
        let (count, what) = match a.kind {
            Move::Attack => (&mut self.attacks, What::Attack(attack_of(a, turn))),
            Move::Reload | Move::ReloadRound => (&mut self.reloads, What::Reload { round: a.kind == Move::ReloadRound }),
            Move::BlockHit | Move::Recoil => return None,
        };
        *count = count.wrapping_add(1);
        Some(Act { who: Who::Npc(a.actor), count: *count, what })
    }
}

/// An attack as `npc_combat` asked for it, as the guests are told it. A blank `a:` key's
/// roll between right and left is taken here, so every game plays the one.
fn attack_of(a: &PlayAttack, turn: Option<u8>) -> Attack {
    let turn = turn.unwrap_or(0);
    if !a.melee {
        return Attack { kind: attack::SHOT, turn, ..Attack::default() };
    }
    if let Some(p) = a.power {
        let kind = match p {
            Power::Normal => attack::POWER,
            Power::Forward => attack::POWER_FORWARD,
            Power::Back => attack::POWER_BACK,
            Power::Left => attack::POWER_LEFT,
            Power::Right => attack::POWER_RIGHT,
        };
        return Attack { kind, turn, ..Attack::default() };
    }
    let pick = a.swing.unwrap_or_default();
    let group = match pick.next {
        Some(NextAttack::Right) => Swing::RIGHT,
        Some(NextAttack::Left) => Swing::LEFT,
        // `NextAttack::stem`'s roll.
        Some(NextAttack::Any) => {
            if pick.rolls[1] < 0.5 {
                Swing::RIGHT
            } else {
                Swing::LEFT
            }
        }
        // A number no attack group has is the weapon's own, as the clip falls back to.
        Some(NextAttack::Numbered(n)) if (Swing::FIRST..=Swing::LAST).contains(&n) => n,
        Some(NextAttack::Numbered(_)) | None => Swing::OWN,
    };
    // `fnv_combat::melee::swing_stem`'s roll.
    Attack { kind: attack::SWING, swing: Swing { group, form_b: pick.rolls[0] >= 0.5 }, turn }
}

/// The attack a copy of another game's actor plays for `told`. `turn`: whether its clips
/// start at the turn told (the host's NPC).
pub(super) fn copied_attack(actor: u32, weapon: Option<FormId>, melee: bool, sights: bool, told: Attack, turn: bool) -> PlayAttack {
    let power = match told.kind {
        attack::POWER => Some(Power::Normal),
        attack::POWER_FORWARD => Some(Power::Forward),
        attack::POWER_BACK => Some(Power::Back),
        attack::POWER_LEFT => Some(Power::Left),
        attack::POWER_RIGHT => Some(Power::Right),
        _ => None,
    }
    .filter(|_| melee);
    let swing = (melee && power.is_none()).then(|| SwingPick {
        next: match told.swing.group {
            Swing::RIGHT => Some(NextAttack::Right),
            Swing::LEFT => Some(NextAttack::Left),
            Swing::OWN => None,
            n => Some(NextAttack::Numbered(n)),
        },
        // The form's roll on the side the other game's fell.
        rolls: [if told.swing.form_b { 0.75 } else { 0.25 }, 0.0],
        turn: turn.then_some(told.turn),
    });
    PlayAttack { actor, weapon, melee, sights: sights && !melee, kind: Move::Attack, power, swing }
}

/// The reload a copy of the host's NPC plays.
pub(super) fn copied_reload(actor: u32, weapon: Option<FormId>, round: bool) -> PlayAttack {
    PlayAttack { actor, weapon, melee: false, sights: false, kind: if round { Move::ReloadRound } else { Move::Reload }, power: None, swing: None }
}

/// Which swing a player's is, from its clip's stem (`attackleft_b`, `attack7_a`): the
/// others' copies of the player play that one. A stem that names neither AttackRight,
/// AttackLeft nor a numbered group is the weapon's own.
pub(super) fn swing_of(stem: &str) -> Swing {
    let stem = stem.to_ascii_lowercase();
    let (group, form_b) = match stem.strip_suffix("_b") {
        Some(g) => (g, true),
        None => (stem.strip_suffix("_a").unwrap_or(&stem), false),
    };
    let group = match group.strip_prefix("attack") {
        Some("right") => Swing::RIGHT,
        Some("left") => Swing::LEFT,
        Some(n) => n.parse().ok().filter(|n| (Swing::FIRST..=Swing::LAST).contains(n)).unwrap_or(Swing::OWN),
        None => Swing::OWN,
    };
    Swing { group, form_b }
}

/// What a guest was told that one of the host's NPCs did, and what its copy played of it.
#[derive(Debug, Default)]
pub(super) struct CopyActs {
    /// The attack count played up to, as the pose carries it (None until the first pose:
    /// the attacks before it are not played).
    played: Option<u8>,
    /// The newest attack told and not played yet.
    attack: Option<(u8, Attack)>,
    /// A reload told and not played yet.
    reload: Option<bool>,
}

impl CopyActs {
    /// Told by the host.
    pub fn told(&mut self, a: &Act) {
        match a.what {
            What::Attack(k) => self.attack = Some((a.count as u8, k)),
            What::Reload { round } => self.reload = Some(round),
        }
    }

    /// The attack its copy begins now, if any: the one told, or a plain one (the default) for
    /// a count nothing was told of. `count`: its newest pose's. `drawn`: its weapon is out
    /// there, without which its copy plays no attack; one told before the pose that says so
    /// waits for it.
    pub fn attack(&mut self, count: u8, drawn: bool, melee: bool) -> Option<Attack> {
        // How far `a` is past `b` on the wrapping count; None: not past it.
        let past = |a: u8, b: u8| Some(a.wrapping_sub(b)).filter(|d| (1..128).contains(d));
        let Some(played) = self.played else {
            (self.played, self.attack) = (Some(count), None);
            return None;
        };
        if let Some((n, told)) = self.attack {
            if past(n, played).is_none() {
                self.attack = None;
            } else if drawn || n == count {
                (self.played, self.attack) = (Some(n), None);
                return Some(told);
            }
        }
        // The pose behind an attack played as it was told: its count is on its way.
        if count == played || past(played, count).is_some_and(|d| d <= AHEAD) {
            return None;
        }
        self.played = Some(count);
        Some(Attack { kind: if melee { attack::SWING } else { attack::SHOT }, ..Attack::default() })
    }

    /// The reload its copy begins now: whether it is one more round. One told while its
    /// copy cannot play it is not kept.
    pub fn reload(&mut self) -> Option<bool> {
        self.reload.take()
    }
}

/// How many attacks a copy may have played ahead of its newest pose's count [design: a pose
/// that changed goes at least 3 times a second (`repl::pose_hz`), and an automatic weapon
/// fires fewer than this between two].
const AHEAD: u8 = 16;

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(melee: bool, kind: Move, power: Option<Power>, swing: Option<SwingPick>) -> PlayAttack {
        PlayAttack { actor: 7, weapon: None, melee, sights: false, kind, power, swing }
    }

    fn told(a: Option<Act>) -> Attack {
        let Some(Act { who: Who::Npc(7), what: What::Attack(k), .. }) = a else { panic!("{a:?}") };
        assert!(k.valid(), "{k:?}");
        k
    }

    /// Each power attack goes to the guests as itself; a plain swing was played for it before.
    #[test]
    fn a_power_attack_keeps_its_direction() {
        let mut n = NpcActs::default();
        for (i, p) in Power::ALL.into_iter().enumerate() {
            let k = told(n.note(&asked(true, Move::Attack, Some(p), None), None));
            assert_eq!(n.attacks as usize, i + 1);
            let copy = copied_attack(7, None, true, false, k, true);
            assert_eq!((copy.power, copy.swing), (Some(p), None));
        }
    }

    /// A combo's swing goes over with its attack group, its form and the turn its clip took;
    /// the clips' own names come out the same on both sides.
    #[test]
    fn a_swing_of_a_combo_is_the_same_clip_on_the_copy() {
        use fnv_combat::melee::swing_stem;
        let stem = |p: SwingPick| swing_stem(&p.next.map_or("own".into(), |n| n.stem(p.rolls[1])), p.rolls[0]);
        for next in [None, Some(NextAttack::Right), Some(NextAttack::Left), Some(NextAttack::Any), Some(NextAttack::Numbered(3)), Some(NextAttack::Numbered(9))] {
            for rolls in [[0.1, 0.1], [0.9, 0.1], [0.1, 0.9], [0.5, 0.5]] {
                let pick = SwingPick { next, rolls, turn: None };
                let k = told(NpcActs::default().note(&asked(true, Move::Attack, None, Some(pick)), Some(2)));
                let copy = copied_attack(7, None, true, false, k, true);
                let p = copy.swing.expect("a swing");
                assert_eq!((stem(p), p.turn, copy.power), (stem(pick), Some(2), None), "{pick:?}");
                // A player's own clips do not go in turn.
                assert_eq!(copied_attack(7, None, true, false, k, false).swing.unwrap().turn, None);
            }
        }
        // A number no group has is the weapon's own.
        for n in [0, 1, 2, 10, u8::MAX] {
            let pick = SwingPick { next: Some(NextAttack::Numbered(n)), ..SwingPick::default() };
            assert_eq!(told(NpcActs::default().note(&asked(true, Move::Attack, None, Some(pick)), None)).swing, Swing::default());
        }
    }

    #[test]
    fn a_shot_is_a_shot_whatever_else_it_was_asked_with() {
        let k = told(NpcActs::default().note(&asked(false, Move::Attack, Some(Power::Left), Some(SwingPick::default())), None));
        assert_eq!(k, Attack::default());
        let copy = copied_attack(7, Some(FormId(0x0E37)), false, true, k, true);
        assert_eq!((copy.power, copy.swing, copy.sights), (None, None, true));
    }

    /// Reloads are counted apart from the attacks, and a block's reactions are neither.
    #[test]
    fn a_reload_is_told_and_no_attack() {
        let mut n = NpcActs::default();
        n.note(&asked(true, Move::Attack, None, None), None);
        assert_eq!(n.note(&asked(false, Move::Reload, None, None), None), Some(Act { who: Who::Npc(7), count: 1, what: What::Reload { round: false } }));
        assert_eq!(n.note(&asked(false, Move::ReloadRound, None, None), None), Some(Act { who: Who::Npc(7), count: 2, what: What::Reload { round: true } }));
        assert_eq!((n.note(&asked(true, Move::BlockHit, None, None), None), n.note(&asked(true, Move::Recoil, None, None), None)), (None, None));
        assert_eq!(n, NpcActs { attacks: 1, reloads: 2 });
        assert_eq!((copied_reload(7, None, false).kind, copied_reload(7, None, true).kind), (Move::Reload, Move::ReloadRound));
    }

    #[test]
    fn a_players_swing_is_read_from_its_clip() {
        assert_eq!(swing_of("AttackLeft_b"), Swing { group: Swing::LEFT, form_b: true });
        assert_eq!(swing_of("attackright_a"), Swing { group: Swing::RIGHT, form_b: false });
        assert_eq!(swing_of("attack7"), Swing { group: 7, form_b: false });
        for own in ["attackthrow", "attack12_a", "attack2", "", "attack"] {
            assert_eq!(swing_of(own), Swing::default(), "{own}");
        }
    }

    fn act(count: u16, kind: u8) -> Act {
        Act { who: Who::Npc(7), count, what: What::Attack(Attack { kind, ..Attack::default() }) }
    }

    /// Told before, with or after the pose that counts it, an attack plays once; the late one
    /// was played plain already.
    #[test]
    fn an_attack_told_plays_once_whichever_comes_first() {
        let power = Some(Attack { kind: attack::POWER, ..Attack::default() });
        let plain = Some(Attack { kind: attack::SWING, ..Attack::default() });
        let mut c = CopyActs::default();
        // What went before its first pose is not played, told or not.
        c.told(&act(255, attack::POWER));
        assert_eq!(c.attack(255, true, true), None);
        assert_eq!(c.attack(255, true, true), None);
        // Told first (the count wraps), then counted.
        c.told(&act(256, attack::POWER));
        assert_eq!((c.attack(255, true, true), c.attack(255, true, true), c.attack(0, true, true)), (power, None, None));
        // With its pose.
        c.told(&act(257, attack::POWER));
        assert_eq!((c.attack(1, true, true), c.attack(1, true, true)), (power, None));
        // Counted, told late.
        assert_eq!(c.attack(2, true, true), plain);
        c.told(&act(258, attack::POWER));
        assert_eq!(c.attack(2, true, true), None);
        // Told before its pose has its weapon out: with that pose.
        c.told(&act(259, attack::POWER));
        assert_eq!((c.attack(2, false, true), c.attack(3, true, true), c.attack(3, true, true)), (None, power, None));
    }

    /// A host without the lane: every count is a plain attack, as before, and a count that
    /// starts again is taken up from there.
    #[test]
    fn counts_alone_play_plain_attacks() {
        let mut c = CopyActs::default();
        assert_eq!(c.attack(200, true, false), None);
        assert_eq!(c.attack(201, true, false), Some(Attack::default()), "a gun's: a shot");
        assert_eq!(c.attack(203, true, true).map(|k| k.kind), Some(attack::SWING));
        assert!(c.attack(0, true, true).is_some() && c.attack(0, true, true).is_none());
        assert!(c.attack(1, true, true).is_some());
    }

    #[test]
    fn a_reload_told_plays_once() {
        let mut c = CopyActs::default();
        c.told(&Act { who: Who::Npc(7), count: 1, what: What::Reload { round: true } });
        assert_eq!((c.reload(), c.reload()), (Some(true), None));
    }
}
