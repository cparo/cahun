# ADR-0130 — Each step starts its own threads and can be abandoned

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #110
- **Architecture:** [Where processing runs](../architecture/preview.md#where-processing-runs)

## Context

[ADR-0067](0067-all-image-processing-runs-on-the-processor.md) spreads processing over the cores with the standard library's
threads, in pieces that do not depend on how many cores there are. It leaves open who starts the threads, how pieces reach them
and how work stops: [ADR-0068](0068-the-preview-is-quick-while-a-control-moves-and.md) abandons an exact preview when a control
moves. The reference machine has 8 fast cores and 4 slow ones.

## Decision

- One module, `editor_core::workers`, shares out all work. A step gives it a list of pieces of a fixed size, and each thread takes
  the next one whenever it is free.
- Each step starts its threads and waits for them to end. The calling thread works too.
- The caller passes a `Workers` value to every step. It holds the most threads to use, and may hold a switch that abandons the work.
- The switch is looked at before each piece. Once it is used, a step gives an error and no image, even if its last piece was done.
- A panic in one piece stops the others, and goes on in the caller.
- No sum is divided between threads. The noise measurement adds up each of its areas on one thread, and fits its line on one.

## Alternatives considered

- **Threads kept between steps**: would save about 0.1 ms per step. Lending them an image needs `unsafe` code or copies, and
  someone would have to end them.
- **An equal share of the image for each thread**: the slow cores would finish last, and the fast ones would wait.
- **Asking whether to go on through a callback or a global setting**: a switch in the same value as the thread limit cannot be
  forgotten in one step, and two photos can be handled apart.
- **Giving the unfinished image back with a note**: it could be shown or exported by mistake.

## Consequences

- Every step that processes an image takes a `Workers` and can fail, even where nothing abandons it.
- Starting threads costs about 0.1 ms per step with 12 threads, or 1 to 2 ms in a quick preview.
- Measured on an M4 Pro, abandoned work stopped within 11 ms, and mostly within 4 ms. The largest piece, a block of Markesteijn's
  algorithm, takes about 4 ms on a fast core.
- A new step must choose pieces small enough for this, and must not divide a sum unless the pieces fix its order.
