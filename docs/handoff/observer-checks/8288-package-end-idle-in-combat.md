# Does a package's end idle play out while its actor is in combat?

Priority: P3
Needs: the base game, a job script and a short recording. Step 3 needs Tale of Two Wastelands and a save on Liberty Prime's march (MQ11).
Spec: #8288; [idles.md §15](../../spec-notes/idles.md); `engine/nvforever/src/idles.rs` (`Playing::breaks_out`)

NVForever now: a package's end idle that poses the legs, asked for while its actor is already in combat, is not broken off by that combat, only by a new one, by walking on or by what stops any idle [hypothesis]. Any other idle that poses the legs is broken off by combat [design: owner 2026-10-31]. Whether the next package's walk breaks it off is the check of #9506.

In the original:

1. Give an NPC by `AddScriptPackage` a package with an end idle that has leg tracks, one that may run in combat (its flags let the actor keep it), and `StartCombat` on an actor it can see but not reach. Let the package end. Sample `IsInCombat`, `IsIdlePlaying` and `GetCurrentAIPackage` every game loop: does the idle start, and for how long does it play?
2. The same with the fight begun half a second after the idle started.
3. At the last gate of the march, record Liberty Prime as his package 0x0A078828 ends: does `LPpylonShake` (0x0008F7BD) play to its end, and is he in combat when it starts?
