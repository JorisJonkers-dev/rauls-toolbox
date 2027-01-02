# Setting up tickets on GitHub

Nothing here can be created while the repository is local. These are the steps for the owner,
to run once after the repository is published. Each command is unproven until then; where the
`gh` CLI may not support a step yet, the step says so.

Set these first:

```sh
export OWNER=JorisJonkers-dev
export REPO=JorisJonkers-dev/rauls-toolbox
```

## 1. Labels

Kind comes from the issue type, so there are no `bug` or `feature` labels.

```sh
gh label create no-task         --repo "$REPO" --color c5def5 --description "Small fix without a Task: at most 25 lines, one area, no new file"
gh label create cross-cutting   --repo "$REPO" --color 5319e7 --description "Touches more than one area; needs owner review"
gh label create deps            --repo "$REPO" --color 0366d6 --description "May change a lock file"
gh label create needs-owner     --repo "$REPO" --color d93f0b --description "Waits for the owner"
gh label create all-os          --repo "$REPO" --color 0e8a16 --description "Run tests on all three platforms"
gh label create good-first-task --repo "$REPO" --color 7057ff --description "Sized for a first contribution"
gh label create claimed         --repo "$REPO" --color fbca04 --description "Has a live claim; set by the claim bot"
```

The `area:*` labels are generated from `areas.toml`. Do not create them by hand:

```sh
cargo xtask codeowners --labels | while read -r name; do
  gh label create "area:$name" --repo "$REPO" --color c5def5 --force
done
```

(`--labels` prints one area name per line. If the flag is not there yet, read the names from
`areas.toml`.)

## 2. Issue types

Types belong to the organisation. Create these seven in the organisation's settings
(Settings, Planning, Issue types), or with the API:

```sh
for type in Epic Feature Task Bug Decision Import Coordination; do
  gh api --method POST "orgs/$OWNER/issue-types" \
    -f name="$type" -f description="See docs/tickets.md" -F is_enabled=true
done
```

GitHub creates Task, Bug and Feature by default; skip the ones that exist. The issue forms in
`.github/ISSUE_TEMPLATE/` name their type with the `type:` key.

## 3. The Project

```sh
gh project create --owner "$OWNER" --title "rauls-toolbox"
gh project list --owner "$OWNER"        # note the number
export PROJECT=<number>
gh project link "$PROJECT" --owner "$OWNER" --repo "$REPO"
```

Fields:

```sh
gh project field-create "$PROJECT" --owner "$OWNER" --name "Priority" \
  --data-type SINGLE_SELECT --single-select-options "P0,P1,P2,P3"
gh project field-create "$PROJECT" --owner "$OWNER" --name "Effort" \
  --data-type SINGLE_SELECT --single-select-options "S,M,L"
gh project field-create "$PROJECT" --owner "$OWNER" --name "Area" --data-type TEXT
gh project field-create "$PROJECT" --owner "$OWNER" --name "Lane" \
  --data-type SINGLE_SELECT --single-select-options "agent,human-only,needs-owner"
gh project field-create "$PROJECT" --owner "$OWNER" --name "Claimed by" --data-type TEXT
gh project field-create "$PROJECT" --owner "$OWNER" --name "Claim expires" --data-type DATE
```

Add a weekly iteration field named "Week" in the Project's settings; the CLI cannot create
iteration fields.

The Lane is "who may take a Task". It is not a tier: "tier" means a source tier only.

The claim bot keeps the claim in its status comment and the `claimed` label. Copying
"Claimed by" and "Claim expires" into the Project fields is a later step; it needs a token
with Project access, which the workflow's own token does not have.

## 4. Views

Views are made in the Project's web page; there is no command for them.

| View | Layout | Setting |
| --- | --- | --- |
| Board | Board | Columns by Status |
| By area | Table | Grouped by Area |
| Stale claims | Table | Filter `label:claimed`, sorted by Claim expires |
| Needs owner | Table | Filter `label:needs-owner` |
| This week | Table | Filter on the current iteration |

In the Project's workflows, switch on "Auto-add to project" for this repository.

## 5. Discussions and the digest

```sh
gh repo edit "$REPO" --enable-discussions
```

That is all: the digest workflow finds the Discussion titled "Daily digest" in the category
"Announcements" itself, and opens it when there is none. GitHub creates that category when
Discussions are switched on, and only maintainers can open a Discussion in it. If the category
was deleted, create it again with the format "Announcement".

## 6. Coordination issues

One pinned Coordination issue per area, for interface changes and planned refactors:

```sh
gh issue create --repo "$REPO" --title "Coordination: <area>" --label "area:<area>" \
  --body "Interface changes, planned refactors and do-not-touch notes for this area."
gh issue pin <number> --repo "$REPO"
```

GitHub pins at most three issues per repository. With more areas than that, keep one pinned
index issue that links to the others.

## 7. The scout

Leave it off until `cargo xtask upstream` exists (phase 6, step 2). Then:

```sh
gh variable set IMPORTS_ENABLED --repo "$REPO" --body "true"
```
