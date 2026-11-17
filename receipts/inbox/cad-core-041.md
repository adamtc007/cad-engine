# cad-core-041 — T8.7: the proa's platform, in envelopes

## Step 0: how the three states and the loop are said (written before the design is committed)

**One design, three variants** in `examples/proa/platform.cad`: `sailing`, `folding` and `folded`. Every figure is a `let`, in `examples/proa/platform-sizes.cad` beside the fold joint's and the socket's. A position that only one state has is its own `let`, named by that state. The frame is x along the hull from its middle, with the beams at x −1850 (beam a) and +1850 (beam b); y across from the hull body's centre line, + toward the ama; z up from the water.

**The loop** runs hull, socket, half, joint, half, socket, ama. The board places along a tree from the ground and only verifies a mate that closes a loop. The four beam halves are tbd envelopes, so every mate through a half waits on it (`pending`) and the board places nothing across it. Each state therefore says where every group stands:
- **Placed by hand and grounded:** the hull body, the four seats, the four lugs and the four halves. A half is grounded so that the board's tree stops at it and does not reach one group through another's pending half.
- **Placed by hand on pending mates:** the pods, the pads and the ama. Also each joint's first knuckle (the knuckle-hull side), which is pending on its half.
- **Placed by hand on their mates:** the other knuckle, the bolts and the stays. Their mates keep that place or refuse it (C0086).
- **Placed by the board from their mates:** the liners, the plugs and the pins.
- **Verified where they stand:** every other mate between made parts, as a closed loop. These are the hinge, the leaf, the lock, the pin heads, each bolt's head on its plug, and each stay's second end on its lug.

The loop mates through the halves (each half on its plug, bolted, and on its knuckle's end plate) are written, and they stay pending. What the board cannot check there is said in the receipt and not worked round.

**The states.**
- **Sailing:** the beams straight, every socket seated, both lock pins in, both stays on. Each stay ends square on its two lugs' faces.
- **Folded:** the halves along the hull beside each other, the joints open 180°, every socket seated again, the lock pins out, the stays off. The ama sits under the ama-side pod, its deck on the two pads.
- **Folding:** the stays off, the lock pins out, every socket lifted (socket.cad's lifted state). The state is the fold's middle station, with each hull-side half turned 45° about its socket toward the other beam, each joint open 90° and each ama-side half turned 45° back; the ama comes straight in. The other stations are the same source with the folding `let`s stepped through the fold (a test).

**The measurements** are read from the build's facts: instance boxes, interference (volume, touching), mate states, the stays' kernel volume and box, and the DoF ledger. A figure that is the test's own arithmetic and not a kernel or board fact is marked as such.
