# Test Case Template

One test case holds exactly one scenario with one `WHEN` block.

```markdown
## Scenario: <title, identical to the front-matter title>

GIVEN <initial context, state, and data>
  AND <further context>
WHEN <the action or event that triggers the behavior>
  AND <further trigger in the same action>
THEN <observable, testable outcome>
  AND <further outcome>
```

Rules:

- Use uppercase `GIVEN`, `WHEN`, `THEN`, and `AND`.
- `GIVEN` carries every precondition: role, state, configuration, and data.
- `WHEN` carries the steps that trigger the behavior.
- `THEN` carries the observable outcome and any resulting state.
- Each step is third-person, present-tense behavior.
- Stay at the behavior level: no internal functions, endpoints, tables, selectors, or other implementation detail.
- Do not add `Feature`, `Background`, `Scenario Outline`, or `Examples`.
- A scenario must be able to fail: name a concrete outcome, not "it works".
- Give each independent outcome, boundary, or error its own test case.
- Put traceability in front-matter references, not in a body section. Reference every covered requirement and NFR and every owning technical specification.
