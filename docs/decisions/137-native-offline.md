# ADR-137 Signed offline installation of native TBND archives

Status: Proposed under [PLUGIN-002-Q](../backlog/active/PLUGIN-002-Q-native-offline.md) for [I388](../iterations/I388-native-offline.md). No implementation before the reviewed claim reaches main.

Extend [ADR-117](117-signed-offline-bundle-installation.md) to permit an explicit offline native profile using [ADR-136](136-native-tbnd-inspection.md). Select the exact host target from signed metadata and store only the complete verified TBND. Execution, automatic activation and publication remain separate.
