# Templates for the brain

Copy one, replace every `<placeholder>`, and delete any line you have no source for.
The `type` values are suggestions: reuse what the brain already has.

- [Fact or reference](#fact-or-reference)
- [Person](#person)
- [Preference](#preference)
- [Decision](#decision)
- [System](#system)
- [Procedure](#procedure)
- [Contradiction](#contradiction)
- [Deprecated concept](#deprecated-concept)
- [Root index](#root-index)
- [Directory index](#directory-index)
- [Log](#log)

Every concept starts with this frontmatter. The templates below show only `type`, the
body, and any keys that differ.

```markdown
---
type: <Type>
title: <Display name>
description: <One sentence that carries the actual fact.>
tags: [<tag>, <tag>]
generated: { by: "<agent>/<model>", at: "<YYYY-MM-DDTHH:MM:SSZ>" }
sources:
  - id: <source-id>
    resource: <URL, /path/in/brain.md, or "a plain description">
    title: <Source title>
---
```

Each footnote used in the body needs its definition at the end of the file:

```markdown
[^<source-id>]: <Source title>
```

## Fact or reference

`type: Reference`

```markdown
<The fact, stated directly.>[^<source-id>]

<Its scope: when it applies, and what the source does not cover.>
```

## Person

`type: Person`. Record only what the agents need to do their work.

```markdown
<Who they are in relation to the user.>[^<source-id>]

# Working with them

* <How and when to contact them, or what they are responsible for.>[^<source-id>]
```

## Preference

`type: Preference`

```markdown
<The preference, as the user expressed it.>[^<source-id>]

<Scope and known exceptions.>
```

If you inferred it from behavior and the user never said it, set `status: draft` and
write what you observed.

## Decision

`type: Decision`

```markdown
# Decision

<What was decided, by whom and when.>[^<source-id>]

# Reason

<Why, including the alternatives that the source mentions.>[^<source-id>]

# Consequences

<What follows from it. Link the concepts it affects.>
```

## System

`type: System`. Set `resource` to its canonical URL if it has one.

```markdown
<What it is and what it is used for.>[^<source-id>]

# Access

<Which connection to use, and which environment variable holds the credential. Never the
credential itself.>

# Behavior to know about

* <Limits, quirks and failure modes that were actually observed.>[^<source-id>]
```

## Procedure

`type: Procedure`. This describes how something is done in the world, such as how to
return a parcel. How an agent performs a task belongs in `playbooks/`.

```markdown
# When

<The situation this applies to.>

# Steps

1. <Step.>[^<source-id>]
2. <Step.>
```

## Contradiction

Use this when new information conflicts with a human-reviewed concept. Keep the `type` of
that concept, and add `status: draft`.

```markdown
[<Existing concept>](<relative/path.md>) says <X>. A newer source says <Y>.[^<source-id>]

A person needs to decide which is right. Until then, the existing concept applies.
```

## Deprecated concept

Keep the original frontmatter, including its `type` and `verified` history. Set
`generated` to you and now, since the meaning changed, and add:

```markdown
status: deprecated
superseded_by: /<path/to/replacement>.md
```

Start the body with the reason, and keep the old text below it:

```markdown
This is no longer current. Use [<Replacement>](<relative/path.md>). <The reason.>
```

Leave out `superseded_by` and the link if nothing replaces it. For a move, keep only this
short body at the old path, and leave `generated` as it was.

## Root index

`index.md` at the bundle root. It is the only index with frontmatter.

```markdown
---
okf_version: "0.3"
title: <Name of the brain>
description: <One sentence on what it covers and when to use it.>
---

# Contents

* [People](people/index.md) - <What the directory holds.>
```

## Directory index

No frontmatter.

```markdown
# People

* [<Title>](<file>.md) - <The concept's description.>
```

## Log

`log.md`. No frontmatter, newest date first.

```markdown
# Log

## <YYYY-MM-DD>

* **Creation**: Added [<Title>](<path>.md). (<agent>, run <run-id>)
* **Update**: <What changed and why.>
* **Deprecation**: <What was retired and what replaces it.>
```
