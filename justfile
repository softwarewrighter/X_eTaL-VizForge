# X_eTaL-VizForge tasks. Each recipe calls a script in scripts/.

# List the recipes
default:
    @just --list --unsorted

# Get and build xetal at the commit in XETAL_COMMIT (work/xetal, bin/xetal)
xetal:
    scripts/xetal.sh

# Get the pinned sibling sources into work/ (all, or: libraries extensions gpu)
siblings *names:
    scripts/siblings.sh {{names}}

# Say which tools the build and the gate need, and which are missing
tools:
    scripts/tools.sh

# Build the host and link bin/vizforge (fetches the pinned sources it is built on)
build:
    scripts/build.sh

# No compiler or clippy warnings in any Rust workspace: before every commit
warnings:
    scripts/warnings.sh

# Rust tests, X_eTaL types, doc examples, tests and lints
test:
    scripts/test.sh

# Run the goldens in reg/ (or pass reg-rs arguments: just reg list)
reg *args="run":
    scripts/reg.sh {{args}}

# ASCII-only markdown for the documents
docs:
    scripts/docs.sh

# The full gate: tools, pinned xetal and siblings, format, warnings, tests, goldens, checklist, markdown
gate:
    scripts/gate.sh

# Run an X_eTaL program with vizforge: the pinned X_eTaL, xtl/ and the host services
run file *args:
    scripts/run.sh {{file}} {{args}}

# Run vizforge with these arguments
vizforge *args: build
    bin/vizforge {{args}}

# The evaluator's measurements for docs/speed.md (runs a kernel, then programs: rays sorting composite png bridge image-ext glass)
speed *args:
    scripts/speed.sh {{args}}

# The hierarchy walk on the GPU (docs/speed.md): bench/bvh.xtl at 1e2, 1e4 and 1e5 triangles
bvh-gpu *args:
    scripts/bvh-gpu.sh {{args}}
