# Diagnostic JSON Report Schema

Export a report with: systrace --report report.json

| Field | Type | Description |
|---|---|---|
| schema_version | integer | Report schema version (1). |
| generated_at_unix | integer | Generation time as UTC Unix seconds. |
| system | object | Serialized system overview. |

The system object uses the same structure as the system JSON output.
Consumers should check schema_version before relying on the report structure.
