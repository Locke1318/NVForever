# Indoors, do comrades that cannot see the player join a fight as they do outdoors?

Priority: P2
Needs: a save in a lit interior with rooms and a group of three hostile NPCs, one in sight of
the player and two in the next room, a weapon that kills in one shot, unattended
Spec: #9443, #9882, [combat-groups.md](../../spec-notes/combat-groups.md) §5

Known [observed: capture job `p53e_comrades_no_view_9443`, 2026-12-24]: outdoors this is
answered, the table is in combat-groups.md §5. Comrades behind a wall join the fight itself
without having detected the player; with the first one dead before that they stay out.

Ours [design, `fnv_game::joining`]: the same rule indoors, a delay of 2 s without a view of
the player [hypothesis].

In the original, the player sneaking, the first of the group in sight of the player and the
other two in the next room, at 500 to 1,500 units:

1. leave the first alive;
2. kill it with one silenced shot about 0.5 s after its fight began;
3. the same about 5 s after.

Log IsInCombat, GetCombatTarget and GetDetected player of all three and
GetPCDetectionState four times a second for 60 s after, with the sneak word on screen.
Report when each comrade joins or searches, and the word after each kill.
