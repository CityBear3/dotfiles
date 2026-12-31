# Role allocation

Pin these bindings in the plan and verify effective settings at each start,
resume and replacement. Check normal and Plan effort for both roots.

| Role | Model | Effort | Execution |
| --- | --- | --- | --- |
| Starting session | gpt-6.3-astra | xhigh | Design and planning at parent |
| Task Lead | gpt-6.3-astra | xhigh | Separate root in linked child workspace |
| implementation-agent | gpt-6.3-astra | xhigh | Native source writer |
| verification-runner | gpt-6-luna | low | Native mechanical checks |
| spec-reviewer | gpt-6.3-astra | high | Native specification |
| implementation-quality-reviewer | gpt-6.3-astra | high | Native implementation and tests |
| design-alignment-reviewer | gpt-6.3-astra | high | Native design |
| risk-reviewer | gpt-6.3-astra | high | Native single perspective |
| focused-reviewer | gpt-6.3-astra | high | Native combined assignment |
| exploratory-tester | gpt-6.3-astra | high | Native agreed exploration |
| Finding Assessor | gpt-6.3-astra | xhigh | Independent read-only session per attempt |

Only the owner launches direct children. No child delegates. Apply depth 1
and at most 16 live native children per lead, or the lower actual limit.
Preserve pending roles in order when capacity is exhausted. Account for other
Tasks and shared resources. Never fall back to another model, infer grants
from a role or use a native agent for independent assessment. An unavailable
binding holds that operation.
