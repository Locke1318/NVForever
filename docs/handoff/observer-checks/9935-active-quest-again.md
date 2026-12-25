# Does choosing the active quest again make no quest active?

Priority: P2
Needs: a save with two or more running quests that have targets; a person at the keyboard, screenshots. Once more with a controller if one is there.
Spec: #9935; docs/spec-notes/pipboy.md §5, DATA, Quests

NVForever now: a click or Enter on a running quest makes it active, and on the active quest it changes nothing, so once the list has a running quest one is always active [design]. A player reports that the original lets go of it [hypothesis]. The GECK wiki export describes the script functions that set and clear the active quest and says nothing of the page; no capture so far uses a quest's row twice.

In the original, at DATA, Quests:

1. Click a running quest that is not active: its square fills. Click the same quest again. Is the square empty now, for every quest?
2. If it is, close the Pip-Boy: are the quest's compass marker and its map marker gone?
3. With none active, open the Pip-Boy again: is a quest selected or marked by itself? Save, load and look once more.
4. With none active, let a new quest start or an objective of a running one come up (`SetObjectiveDisplayed`). Does that quest become active?
5. Steps 1 and 2 with Enter, and with a controller's A button.

Report what each step shows, with a screenshot of the list and of the compass after steps 1 and 2.
