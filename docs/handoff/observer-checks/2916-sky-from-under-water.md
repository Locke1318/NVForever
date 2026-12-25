# How much of the sky shows from under water, by depth?

Priority: P3
Needs: unattended, god mode; screenshots
Spec: #2916, [world.md](../../spec-notes/world.md) §6 "Under-water colour"

Noon in clear weather is recorded and built (world.md §6 "The clouds through the surface"):
the surface and the under-water fog each veil the clouds by the fog's share. Left: the cloudy
weather and 23:00 in the list below, which also tells whether the stars and the moon are
veiled like the clouds or lost like the clear sky.

In the original, `NVWastelandClear`, 12:00, Lake Mead in WastelandNV cell (28, 16), HUD off,
clock stopped, the eye 20, 60, 180 and 400 units below the surface:

- a frame level, 45 degrees up, and 85 degrees up at each depth, facing north, and one
  45 degrees up towards the sun;
- the same 85 degrees up frame at 60 units with `NVBlackMountainWeather` (a cloudy sky) and
  at 23:00;
- whether clouds or the sun can be told in any of them, and the display colour in the middle
  of the up frames, and of the brightest and the darkest patch.
