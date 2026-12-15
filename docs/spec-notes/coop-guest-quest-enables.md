# Co-op guest quest scripts and placed references

The host controls which placed references are enabled. During a guest's periodic
quest scripts and their synchronous stage results, Enable, Disable, EnableAlt and
DisableAlt have no effect on placed references. Console commands and OnActivate
blocks still work, including activations triggered by a quest. Host and solo
scripts are unchanged.

In FalloutNV.esm, Wild Wasteland SCPT 000ED510 toggles REFR 000ED563. When
only the guest had the trait, its quest could make items appear for about
0.6 seconds before the host's digest correction reversed the change.

In pair runs, granting the trait to the guest with `addperk` no longer caused
the guest's world to diverge from the host's.
