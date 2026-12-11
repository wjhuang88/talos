# I361 decision candidate for independent review

Proposed disposition for #1241: retain A. The ordinary Scoop evidence does not establish a viable B contract for #919. This is an evidence-limited finding about the selected installation. Independent review may identify a concrete enforcer or confirm infeasibility.

## Authority and interval

| Principal or input | Asset and interval | Proposed enforcer | Evidence gap or rejection condition |
| --- | --- | --- | --- |
| Operator selecting Git | Launcher identity at dispatch | Existing launcher binding | Selection identifies a launcher. The independent probe delegated twice. Product writer identity is unknown. |
| Installation controller | Delegated EXE and dependencies from discovery through writer exit | Candidate B assumes stable installation contents | Even granting this assumption leaves dependency selection outside the installation and repository/cwd influence unresolved. |
| Concurrent same-user process | Module namespace and attribute source or absence through use | Broader B assumes relevant concurrent mutation excluded | A quiescent user does not constrain preexisting repository-controlled inputs. Reject if the same principal controls trusted selection and a repository-influenced search location without demonstrated separation. |
| Repository, model, cwd, config and environment | Effective query and write context, including SYSTEM and GLOBAL | Talos must bind exact source or absence, freeze context and reject stale evidence | Discovery stopped before the actual writer. Future source substitution or an unbound absence invalidates the candidate. |
| Caller requesting effects | Specific approved operation through completion | Existing effect authorization and one-use lifecycle checks | Denial, stale context, replay or cancellation before dispatch must prevent dispatch of the affected write. Cancellation during execution is not rollback: already authorized effects may persist and partial or uncertain effects must be reported truthfully, without automatic retry (ADR-089 §6). Selecting a program supplies no operation grant. |

## Platform evidence

Windows 25H2 with Scoop Git 2.36.1: the probe traced the shim, cmd/git.exe and mingw64/bin/git.exe. The archive comparison supports provenance of seven sampled installation files. ETW lacked load-time hashes. Policy GUID and binary identity are known, but per-image enforcement and writer coverage are undetermined. The observed missing user attributes path applies to that query only. Neither proposed exclusion establishes the full interval on this evidence.

Linux: assess the selected executable, interpreter or delegated writer, dynamic dependencies and attribute namespace for the actual deployment. No Linux observation in this case establishes that repository/cwd inputs are separated from those selections. macOS: separately assess the selected executable, delegated processes, loaded libraries and attribute namespace. The Windows policy and archive receipts supply no macOS enforcement evidence. Both portability judgments remain undetermined.

## ADR delta and migration proposal

Retain the existing supported native query and rejection paths. A future Git-specific proposal would have to identify who enforces writer selection, dependency isolation and exact attribute source through use, and preserve each invocation's effect budget. A reusable host contract would additionally need independent evidence for each caller's delegation and effect semantics. This study supplies no justification for a shared registry or API. Existing callers retain their current admission and failure behavior. Document an unsupported discovery result as a rejection before write.

## Independent review criteria

1. Identify any repository-controlled selection input that remains admissible under either assumption. An unresolved input defeats that candidate.
2. Require source identity or justified absence to survive through the approved writer. Include SYSTEM and GLOBAL independently.
3. Check denied authority, stale context, pre-dispatch cancellation and replay against the existing one-use boundary. Separately test cancellation during execution, truthful partial or uncertain effect reporting and absence of automatic retry; do not require rollback.
4. Product acceptance requires separate Talos-entry 17 MiB Checkout and Commit cases, each with its own fixture, writer evidence and expected repository changes. Compare a supported newer Git under the same semantics. These are future acceptance criteria. No new run was performed.
5. Record whether either candidate survives and name the evidence for each claimed guarantee. Keep #919 open pending its own product acceptance.

Sources: [I350 proposal](i350-external-native-program-trust-boundary.md), [I324 native evidence](https://github.com/wjhuang88/talos/blob/c12bac083f095109bc0e6bcfa37c1f970cefdaa3/docs/reference/WINDOWS-VALIDATION-2026-12-08-I324.md), [release comparison](https://github.com/wjhuang88/talos/issues/919#issuecomment-7509930343), [research intake](https://github.com/wjhuang88/talos/issues/919#issuecomment-7518699789).
