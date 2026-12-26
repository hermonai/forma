# Check a design against requirements

A part can rebuild cleanly and still be too wide or too heavy. Start with dimensions the part must meet. For example, the bracket in the [source examples](https://github.com/hermonai/forma/tree/main/examples/engineering) needs a width between 59.9 and 60.1 mm and a mass of at most 30 g.

![Bracket created from a parametric recipe](../generated/bracket.png)

## Check a saved part

Run these commands from the FORMA repository with a current CLI on your path.

```sh
forma run examples/bracket.json --save bracket.sc
forma inspect bracket.sc --requirements examples/engineering/bracket-limits.json
```

Look at `requirements.checks`. A positive margin is the distance to the nearest limit. A negative margin is the amount by which the part misses the limit. A missing measurement needs review. Verify the assigned material before using a mass result.

## Compare alternatives

Try a width of 58 mm by adding `--param "width=58 mm"` to the inspection command. The modified part is lighter but misses the lower width limit by 1.9 mm. The CLI reports the failure without saving that change. Repeat with 59.95 mm.

In an MCP session, ask the agent to call `check_requirements` with the same limits and report the document ID and revision. Discuss any proposed changes before applying them. Repeat the check after editing and reopen the saved design.

## Review a multi-body design

Look up body names in `forma inspect`. In the brief, use `"bodies": [{"name": "Lid", "mass_g": {"max": 26}}]` to check the lid separately. You can also specify an exact material name and a density interval in g/cm³. An unresolved name needs review. A `keep_out` box checks world bounds. Investigate any possible overlap before accepting the part.

The study runner can test a grid of parameter expressions or use passing and failing measurements to narrow an interval. Its optional HTML report shows alternatives, margins and trade-offs offline. A report never applies the proposed edits.

[Complete comparison and automation example](https://github.com/hermonai/forma/blob/main/docs/engineering-studies.md) · [Command line](cli-reference.md)
