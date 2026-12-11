# Build the blip documentation. Requires uv (https://docs.astral.sh/uv/).

SPHINXOPTS ?= -W --keep-going
SOURCEDIR   = source
BUILDDIR    = _build
SPHINX      = uv run sphinx-build

# Sphinx fails in a locale without UTF-8.
export LC_ALL ?= C.UTF-8

.PHONY: help html linkcheck serve clean verification

help:
	@$(SPHINX) -M help "$(SOURCEDIR)" "$(BUILDDIR)" $(SPHINXOPTS)

# The tests of each requirement, from the `verifies` comments in the code, for the
# boxes of the requirements.
verification:
	@python3 trace.py tests

# trace.py checks the links and statuses of the requirements, from the needs.json
# of the build.
# verifies REQ_DOC_BUILD
html: verification
	@$(SPHINX) -M html "$(SOURCEDIR)" "$(BUILDDIR)" $(SPHINXOPTS)
	@python3 trace.py

# Check the links to other sites; needs the internet. Run it before each release.
# It fails on broken links; without -W, as needflow warns for builders other than
# html.
# verifies REQ_DOC_LINKS
linkcheck: verification
	@$(SPHINX) -M linkcheck "$(SOURCEDIR)" "$(BUILDDIR)" --keep-going

serve: verification
	uv run sphinx-autobuild "$(SOURCEDIR)" "$(BUILDDIR)/html" --open-browser

clean:
	rm -rf "$(BUILDDIR)"

# Not remade by the catch-all.
Makefile: ;

# Catch-all: forward other targets (latexpdf, linkcheck, ...) to sphinx-build.
%: verification
	@$(SPHINX) -M $@ "$(SOURCEDIR)" "$(BUILDDIR)" $(SPHINXOPTS)
