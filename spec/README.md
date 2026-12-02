# Synchronized contract

The player subset `sxapi-v1-client.openapi.json` is synchronized from server source `31e0acbf5cdc84814dc0332b0a5d48957a306e75` (0.9.0-rc.29, Build 20261202.001, the commit of the server tag `v0.9.0-rc.29`), with minimum candidate 0.9.0-rc.9. `SOURCE.json` is BOUND to those bytes, with no published release reference and compatibility still NOT_VALIDATED. Source synchronization is not SDK CI or integration acceptance.

Only the player subset is published here (decided 2026-11-15). `tools/sync_spec.py` still takes the reviewed full export as an input to prove that every subset operation and component is an exact copy of the server contract, records the full export's SHA256 and size in `SOURCE.json` (`upstream_full_export`, `published: false`) and writes only the subset, the operation and SDK-shape inventory and `SOURCE.json`. Administration operations are not part of this repository. Do not copy a historical URL-ticket contract or hand-edit synchronized files.
