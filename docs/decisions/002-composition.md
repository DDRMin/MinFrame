# ADR 002 · Keep presentation in mpv

Accepted for the pinned development build, conditional on revalidation for each update.

Phase 2 update in [ADR 003](003-monitor-and-recovery.md) retains this ownership contract and replaces manual-only recovery with one bounded session rebuild.

Use gpu-next with gpu-api and gpu-context set to d3d11, d3d11-output-mode set to composition and positive d3d11-composition-size. The [mpv manual](https://mpv.io/manual/master/) documents display-swapchain as an int64 address. The [VO accessor](https://github.com/mpv-player/mpv/blob/5338090dfa2481ae6097ec998b514516c5bd3f7c/video/out/vo.c) returns a pointer without transferring ownership. The [D3D11 backend](https://github.com/mpv-player/mpv/blob/5338090dfa2481ae6097ec998b514516c5bd3f7c/video/out/d3d11/context.c) releases the chain on teardown.

Only acquire the initial reference after synchronous idle VO creation, before files, input or other clients can reconfigure it. Never turn a later sampled address into a COM reference. The prototype fails closed on detected change. Revisit this assumption if the VO starts asynchronous recreation or other clients are added. A recovery design should recreate the entire idle session or use an upstream synchronized reference handoff.

The host creates a [DirectComposition device](https://learn.microsoft.com/en-us/windows/win32/api/dcomp/nf-dcomp-dcompositioncreatedevice2) and binds the DXGI chain. Public render_d3d11.h describes a separate application-managed route that would require frame scheduling, synchronization and device management. HWND embedding is another fallback with different overlay constraints. Neither is needed for this smoke path.

The current composition code lacks automatic target display colour and reference-luminance discovery in this mode. The output-query log error matters even with successful presents. Validate colour spaces, display transitions and HDR/SDR before making quality claims.
