# Which way do the weapons whose model root is turned point in third person?

Priority: P3
Needs: a save with the player in the open in daylight; a person at the keyboard;
screenshots from the side; Old World Blues and Lonesome Road for the last two weapons
Spec: #9461, [actors.md](../../spec-notes/actors.md) §9.2 "The held model's own root"

NVForever leaves out the held model root's own transform for the player and for NPCs
[hypothesis: the ten turned models lie as their unturned siblings do only without it].

In the original, third person, each weapon added with `player.additem`, equipped, drawn and
then holstered, a screenshot from the player's right side each time:

1. the plain Missile Launcher (0x00004340), then the unique one (0x00162019);
2. the plain Tesla Cannon (`WeapTeslaCannon`, 0x000E2BEC), then
   `WeapNVTeslaCannonUnique` (0x0015A47F) or Elijah's (Old World Blues, 0xXX01199E);
3. the SMMG (Lonesome Road, 0xXX008858).

Report whether each unique weapon lies on the shoulder and on the back as the plain one
does, muzzle forward. One NPC holding any of them (`additem`, then `equipitem` on the
NPC) says the same for NPCs.
