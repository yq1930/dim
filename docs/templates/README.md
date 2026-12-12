# Document templates

These templates describe the structure of each document. See [ADR 008](../adr/008-documentation-ownership.md) for documentation ownership.

| Type | Template | Example |
| --- | --- | --- |
| ADR | [adr.md](adr.md) | [ADR 008](../adr/008-documentation-ownership.md) |
| Feature or plugin design | [design.md](design.md) | [Web](../design/plugins/Web.md) |
| Contract | [contract.md](contract.md) | [Session access](../design/contracts/session-access.md) |

Document type comes from the existing path; there is no manifest. Older examples still carry
status lines from before ADR 008; do not copy those lines.

Use the template for the document's own layer. An ADR records a decision; a design records what
one owner provides and requires; a contract records one cross-module interface. Do not copy
another module's mechanism into a design.

Technical detail stays. Put public terms and invariants in the contract or design body, language
spelling in a binding appendix, and current implementation facts in architecture documents.
