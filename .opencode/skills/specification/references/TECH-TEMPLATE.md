# Technical Specification Template

Use the headings that the behavior surface needs and omit the rest. Every statement is normative, observable behavior, not requirement text.

```markdown
## Description

<One paragraph: the behavior surface this specification owns, and the adjacent surfaces it excludes. Name the owning specification for an excluded surface.>

## <Behavior area>

- <What the system does, under which conditions, for which actor or input.>
- <Inputs, outputs, units, ranges, defaults, precision, and ordering where material.>
- <States, flows, and lifecycle transitions.>

## <Behavior area>

- <Interface, command, option, file, format, or data contract.>
- <Validation rule and the exact outcome when it fails.>
- <Empty, invalid, boundary, limit, and failure behavior.>

## Validation and Errors

- <Rule, triggering condition, resulting outcome, and any user-visible message constraint.>

## Limits

- <Capacity, performance, size, or other measurable limit and its measurement conditions.>
```

Rules:

- One behavior statement per bullet.
- No implementation steps, source code, test steps, or acceptance criteria.
- No requirement text, user stories, traceability lists, or task, milestone, or release IDs.
- References carry traceability; the body carries behavior only.
- Use the same term for the same concept as the glossary.
- State a material default, unit, range, boundary, and failure outcome explicitly.
- Keep the description short; its job is the boundary, not a summary of every rule.
