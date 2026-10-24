# Gap-complete route-pair relocation

The frozen05 cheap descent can move one to three consecutive jobs but only to
gaps adjacent to one of a donor job's nearest32 jobs. A crossing near edge can
nominate two routes even when the best insertion gap within their recipient
route is absent from that donor's candidate gaps. This isolated experiment
adds one gap-complete single-job scan for those route pairs after ordinary
descent stalls. It retains guide-entry capture and the entire frozen05 search
and publication pipeline.

The policy is fixed before native costs: nominate both orientations before
stamp skip, scan in first-encounter order, select only after complete pair
coverage, reuse current complete directed penalties and accepted-move
transactions, capture feasible best through the original path, then resume
cheap descent. An unchanged completed pair can be skipped at equal stamps.
The local cache discards currently un-nominated historical pairs to keep sparse
memory; this can rescan later pairs without suppressing untested work.

Native Config is unchanged except the new enabled flag. There is no extra
time, RNG, phase budget or case tuning. The old optional SWAP phase follows
relocation and remains off in native full mode. Canonical scheduler, independent
verifier and incumbent floor still gate publication. A private soft improvement
is not permission to publish an infeasible route.

The primary risk is overhead: collecting nominations on every cheap edge can
reduce offspring, and 20ms hard200-job education may never reach the new phase.
Full-gap coverage alone establishes no quality benefit. Record actual phase
reach and truncations, accepted path gains, route closures/openings and real
resources; avoid attributing those counters to final elite publication.

The detailed pre-cost policy, independent test gates, immutable reference
construction and original11 fresh-control protocol are saved in
results/competition-round5/relocate-star/PROTOCOL.md. No new confirmation days
or production integration are included. The final17 release-focused tests and strict Clippy pass; the isolated binary
6f94f79c56e031e5e953342b100e3cac17acea0e7bad5a5ffbcfcfddcc01505e
is pinned with its27-file source closure. Native quality is not yet measured.
The campaign now requires four fresh backends including frozen05 so overhead
and extra gap coverage can be assessed against their exact parent algorithm.
