# Requirement Contexts

## Contexts

### Project Setup and CLI Access
Purpose: Initialize projects, configure Papyrus, and expose shared command-line behaviour.
Scope: initialization, configuration reads and writes, directory selection, identifiers, command outcomes, diagnostics.
Terms: **Seed** (GLO-013), **Record Category** (GLO-014)
Boundaries: record lifecycles belong to their category; document shapes belong to Project Documentation.
Groups: REQ-001 / NFR-002, NFR-004

### Backlog
Purpose: Manage tasks, milestones, and releases and the relationships that order work.
Scope: task, milestone, and release records; **Blocked By** relationships; **Implement** goals; **Reference** associations; **Acceptance Criterion** numbering and removal; readiness; backlog board order.
Terms: **Task** (GLO-004), **Milestone** (GLO-002), **Release** (GLO-003), **Reference** (GLO-020), **Blocked By** (GLO-021), **Implement** (GLO-022), **Acceptance Criterion** (GLO-023)
Boundaries: document and decision records are named by relationships but managed in their own contexts; board presentation belongs to Local Web Interface.
Groups: REQ-002 / NFR-007

### Decision Records
Purpose: Record and settle architectural decisions.
Scope: decision types, Nygard content, statuses, supersession, archiving.
Terms: **Decision** (GLO-001), **Decision Type** (GLO-018)
Boundaries: general references are defined in Project Documentation; a milestone may implement a decision record.
Groups: REQ-004

### Project Documentation
Purpose: Manage config-defined document records and their metadata.
Scope: simple, grouped, and formatted records; front matter; document types; fields; views; reference semantics; acceptance criteria are not a document key.
Terms: **Document** (GLO-017), **Document Type** (GLO-005), **Simple Record** (GLO-006), **Grouped Record** (GLO-007), **Formatted Record** (GLO-008), **Field Specification** (GLO-009), **Role** (GLO-010), **Group Record** (GLO-011), **Member Record** (GLO-012), **Record Model** (GLO-019), **Reference** (GLO-020)
Boundaries: lifecycle categories and configuration shape belong to Record Categories; backlog relationships belong to Backlog.
Groups: REQ-005 / NFR-004

### Local Web Interface
Purpose: Browse and edit records in a local browser.
Scope: serving, lists, record views, links, board, parity, math and diagrams.
Terms: **Record** (GLO-016), **Task** (GLO-004), **Milestone** (GLO-002), **Reference** (GLO-020)
Boundaries: command-line behaviour belongs to Project Setup and CLI Access; document type shapes belong to Project Documentation.
Groups: REQ-006 / NFR-001, NFR-005, NFR-007

### Record Categories and Configuration
Purpose: Define the three categories and config-defined document types.
Scope: backlog, decision, document categories; fixed and configurable lifecycles; document_types; dynamic commands; validation.
Terms: **Record** (GLO-016), **Record Type** (GLO-015), **Record Category** (GLO-014), **Document Type** (GLO-005), **Decision Type** (GLO-018), **Record Model** (GLO-019), **Seed** (GLO-013)
Boundaries: individual record content belongs to the category contexts.
Groups: REQ-007 / NFR-002

### User Documentation
Purpose: Provide installed manual pages and command help.
Scope: man pages, per-command help, help command.
Terms: none
Boundaries: the commands documented are defined by their own contexts.
Groups: REQ-008 / NFR-003

### Search
Purpose: Find records across all categories.
Scope: one free-text query, type filters, limit, archived exclusion.
Terms: **Record** (GLO-016)
Boundaries: search ranking and indexes are implementation details.
Groups: REQ-009

### Offline Operation
Purpose: Keep the browser usable without a network.
Scope: local assets, local links, no external request.
Terms: none
Boundaries: performance belongs to Performance.
Groups: NFR-001

### Security
Purpose: Bound input handling and diagnostics exposure.
Scope: sanitization, no record content in diagnostics, configuration validation.
Terms: none
Boundaries: filesystem containment belongs to Persistence.
Groups: NFR-002

### Implementation and Distribution
Purpose: Fix implementation language and Debian packaging.
Scope: Rust core, statically linked binaries, packages, packaged man pages.
Terms: none
Boundaries: licensing belongs to Licensing.
Groups: NFR-003

### Persistence
Purpose: Fix storage format, store set, and project boundary.
Scope: UTF-8 YAML and Markdown, stores, path containment.
Terms: none
Boundaries: encoding of relationships belongs to Backlog and Project Documentation.
Groups: NFR-004

### Browser Compatibility
Purpose: Fix the supported browser floor.
Scope: supported browsers and graceful degradation.
Terms: none
Boundaries: layout belongs to the browser UI specification.
Groups: NFR-005

### Licensing
Purpose: Fix the project license and third-party constraints.
Scope: license, dependency licenses, bundled assets.
Terms: none
Boundaries: packaging belongs to Implementation and Distribution.
Groups: NFR-006

### Performance
Purpose: Set latency targets for the document engine and browser.
Scope: list and view latency, corpus size, measurement.
Terms: none
Boundaries: functional behaviour belongs to the functional contexts.
Groups: NFR-007

## Relationships
- Project Setup and CLI Access -> all contexts: initializes and configures the records every context manages.
- Backlog -> Project Documentation: a milestone's **Implement** values name document records; **Reference** values may name any managed record.
- Backlog -> Decision Records: a milestone's **Implement** values name decision records; **Reference** values may name any managed record.
- Project Documentation -> Record Categories and Configuration: document types are declared by configuration.
- Local Web Interface -> Backlog: renders the backlog board, task and milestone views, and relationship links.
- Local Web Interface -> Project Documentation: renders document lists and views.
- Search -> Backlog, Decision Records, Project Documentation: one query across every managed record.
- User Documentation -> all contexts: documents their command surfaces.
- Persistence -> all contexts: fixes the storage format and project boundary.
- Performance -> Local Web Interface: measures list and view latency.
