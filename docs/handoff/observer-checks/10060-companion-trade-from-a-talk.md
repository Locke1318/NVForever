# When does a companion's inventory open that is asked for in conversation?

Priority: P3
Needs: a save with a hired companion; a person at the keyboard, or video with sound.
Spec: #10060; docs/design/followers.md §5

The companions' trade lines call OpenTeammateContainer from their begin script and do not end the conversation [observed: the records].

NVForever now: the line is said, then the inventory opens over the conversation, and closing it brings the companion's topics back [design] (`fnv_game::Game::open_held_container`).

In the original, talk to a companion and choose the trade topic:

1. Does the inventory open before the line, over it, or after it? Is the line heard while the menu is up?
2. Skip the line with a click: does the inventory open at once?
3. Close the inventory: are the companion's topics back, or is the conversation over?

Report the order, with times from the video if there is one.
