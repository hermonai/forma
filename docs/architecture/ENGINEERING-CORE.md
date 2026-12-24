# From sketch to measured body

[Review engineering limits](../engineering-studies.md) on the measured bodies after rebuilding. World-axis spans use the outermost limits of every placement. Volume and mass totals count each placement.

1. Resolve a command and its input schema from `forma commands --schemas`. The enabled state depends on the active document and workspace.
2. Constrain sketch entities on a plane. Check remaining degrees of freedom and conflicting dimensions before using the profile.
3. Apply a feature through the engine. The document stores editable inputs and references. Rebuilding may change topology, so inspect dependent selections and errors after edits.
4. The [kernel layer](../design/kernel-layer.md) isolates the geometric backend. Keep the kernel, units and route fixed during a before-and-after comparison.
5. Compare body count, bounds, closedness, volume, surface area and centre of mass. For a drawing, check projected views, scales and annotations as well.

For a small end-to-end example, run [the bracket recipe](../../examples/bracket.json) using the [development checks](../development/TESTING.md). A faceted preview is insufficient to validate exact topology.
