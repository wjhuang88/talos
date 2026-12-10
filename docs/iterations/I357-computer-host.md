# I357 Managed desktop host

Status: Complete

Completion Commit: 47e13442e893f54e99376e069425e5ea9419b4b6

Validation: independently reviewed implementation and passing CI in [#1218](https://github.com/wjhuang88/talos/pull/1218).

[COMPUTER-001-C](../backlog/active/COMPUTER-001-C-host-admission.md) owns the runnable managed-tool conformance suite and SDK reference. The suite must drive permission resolution and the final dispatch gate through the same API an embedding host uses, observe executor call counts and inspect the output sent to the model and durable history.

## Selection

Carry forward the I356 selection inventory. I355 research is complete; B implementation #1214 is the dependency for activation. Preserve existing I334, I339 and I340 ownership. Select C to connect the B SPI to Talos authorization and projection. D retains standalone helper work; PLUGIN-002 owns formal transport and delivery. No native desktop access is required to validate this host slice.
