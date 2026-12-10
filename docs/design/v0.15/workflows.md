# v0.15 player and author workflows

## W15-01 — First session as a Lone Founder

Choose the preset, inspect starting resources and world conditions, then embark. Learn movement, inspection and inventory through the actual avatar. Gather an obtainable resource, craft a basic tool, establish shelter, obtain food and sleep. Switch to Colony mode and inspect the same resident's job, inventory and needs. Recruit only through an ordinary offer or scenario-defined encounter.

A tutorial step can be skipped without granting its reward or forcing its action. If the founder loses a tool, the lesson explains a valid recovery route. A failed action displays its actual reason rather than a generic “try again.”

## W15-02 — Charter settlement and winter recovery

Select a charter and review each resident's skills, traits and starting goods. Assign work and construct shared shelter. Establish food and storage. When winter exposes a shortage, open the stock forecast, inspect its assumptions, identify spoilage or production loss, and choose a feasible response. The game explains consequences without promising that every difficult seed is harmless.

## W15-03 — Pursue an ambition

Open the journal and compare tracks. Select a goal, inspect its prerequisite milestones and evidence rules, and pin relevant controls. Progress through ordinary gameplay. At completion, inspect the receipt and reward source. Continue the same save. Deselecting the track hides guidance but does not delete history or reclaim earned rewards.

## W15-04 — Find a production bottleneck

```mermaid
flowchart TD
    A[Output below target] --> B[Open production dashboard]
    B --> C[Select blocked order]
    C --> D{Primary reason}
    D -->|Input| E[Inspect source and incoming reservations]
    D -->|Power| F[Inspect allocation and generators]
    D -->|Labour| G[Inspect eligible workers and schedules]
    D -->|Output| H[Inspect destination capacity]
    E --> I[Issue ordinary corrective command]
    F --> I
    G --> I
    H --> I
    I --> J[Observe committed recovery]
```

The dashboard does not automatically “fix” the problem by editing a stock count. Each corrective action names costs and authority.

## W15-05 — Understand a social incident

Open the resident's explanation, inspect the observed incident, relevant memories, personal values and group obligations. Show what the resident knows, not hidden universal truth. Inspect relationship changes and possible player actions such as mediation, changed work arrangements or care. A valid explicit order can still be issued; the explanation previews possible consequences without inventing an automatic refusal.

## W15-06 — Continue after a setback

A flood, failed expedition or disease outbreak may destroy progress without ending the campaign. Use incident history, rescue controls, stock recovery and diplomatic options to stabilise. Ambition history remains, while current maintenance status reflects the setback. If the controlled avatar dies, choose an eligible successor under existing rules; the tutorial must not resurrect the actor.

## W15-07 — Create a scenario

Choose a template, name the package and namespace, set starting actors, resources, world traits and rules, then choose optional goals and lessons. Run validation. Resolve missing sources, unreachable starting positions, invalid references and incompatible capabilities. Preview in an isolated seeded session. Inspect useful-work and resource counters. Export the ordinary package and load it through normal admission.

Authoring cannot copy assets without attribution metadata or silently publish a package. Exported data must be readable and editable outside the UI.

## W15-08 — Join and resume multiplayer

Join a compatible server, review colony permissions, select an authorised colony and receive current state. Disconnect during a queued order and reconnect. The interface shows committed progress and acknowledged requests; it does not replay the order as a new one. Another player's private information remains hidden.

## W15-09 — Upgrade a long campaign

Read the version and package compatibility report. Preserve the original save, run supported migrations, and inspect the outcome before replacing the active slot. If required content is missing, show affected definitions and a clear recovery path. A newer unsupported save is rejected before partial world admission.

## W15-10 — Change settings transparently

Open world settings, inspect the current preset and individual values, change a supported setting, review the effective tick and consequences, and confirm. Existing biological age is preserved; only future increments change. Local UI/audio preferences remain separate from server rules. Creative mode labels explicit resource creation receipts in the campaign history.
