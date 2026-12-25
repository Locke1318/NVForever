# What does choosing a row of the Pip-Boy's Ammo tab do to the weapon in hand?

Priority: P2
Needs: any save; a person at the keyboard, screenshots.
Spec: #10053; docs/spec-notes/pipboy.md, ITEMS (with numbered check 288, the dim rows)

NVForever now: a row that the weapon in hand fires is loaded, its mark moves at once, the magazine is emptied and the weapon reloads once the game runs again, as Ammo Swap does; the loaded row and a dim row do nothing. The player can equip ammo in the Pip-Boy [documented: GECK wiki, Playable Items]; all the rest is [hypothesis].

In the original, carry two kinds of ammo that one weapon takes (.357 Magnum and .38 Special with a .357 revolver) and one that it does not, with the weapon out and its magazine full:

1. Open ITEMS, Ammo and choose the kind that is not loaded. Does its square fill at once, and which sound plays? Close the Pip-Boy: does the weapon play its reload, and what are the two counts on the HUD before and after?
2. Choose the loaded kind. Does its square go away, and what does the weapon hold afterwards?
3. Choose the ammo the weapon does not take. Does anything happen (a sound, a message)?
4. Repeat step 1 with the weapon holstered: when does it reload?

Report each step's result, with a screenshot of the list before and after.
