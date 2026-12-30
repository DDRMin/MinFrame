# ADR 007 · Source distribution and user library choice

DDRMin licenses original application code under GPL-3.0-or-later and dedicates the listed original graphics under CC0-1.0 to the extent possible. Keep upstream terms intact. Separate the rights grant on the source from review of a particular binary combination. A release needs both a complete source set and reviewed redistribution evidence.

Amend [ADR 001](001-native-loading.md) only for an explicitly trusted local modification. Users can replace the adjacent DLL without rebuilding the application. Match the actual SHA-256 to a per-user approval bound to its canonical path. Never obtain a load path from that approval. A global bypass or a sidecar supplied by the same ZIP would let a distributor select arbitrary code. The existing PE, read lock, restricted search, export and API checks remain. Only consult the registry after a mismatch. CI stage, package and SDK checks always require the original digest.

Provide the exact application sources and locked crate archives alongside binaries. A DLL replacement facility does not address static libraries inside that DLL. Require their sources, patch sets, build inputs and any necessary relink materials independently, including the full SDK contents before mirroring it. Keep release preparation separate from human approval of public publication.
