# Public distribution and directory submission

The repository is available under Apache-2.0. A public source repository and a
public plugin-directory listing are separate distribution routes. The package
currently has a root plugin manifest, portable skills, local Rust CLI/MCP tools and
cross-platform CI. Public release readiness is not established until the checks in
[RELEASE-READINESS.md](RELEASE-READINESS.md) pass on the exact release candidate.

## Open-source distribution

Before tagging a release:

1. Confirm the package metadata and publisher/copyright attribution with the release
   owner; retain required Apache license notices.
2. Generate the archive from a clean tagged commit and inspect its full contents.
   Exclude support snapshots, caches, credentials, personal configuration and
   unrelated local artifacts.
3. Attach the changelog, supported-host matrix, install instructions, exact-source
   test/CI evidence, dependency and license inventory, and security finding
   dispositions.
4. Verify archive checksums and available provenance/signing evidence.

The historical 0.3.0 package was skills-only. Current source includes the Rust planning
kernel and stdio MCP interface, but a package build does not prove installation in
each named host. See the release plan for tested, untested and unsupported host states.

## Plugin directory submission

Directory requirements change over time. Before submission:

1. Review the current directory eligibility, metadata, service, privacy, support and
   terms requirements for the selected directory.
2. Use accurate publisher/developer metadata and the real endpoint, if a hosted service
   is part of that directory's current requirements.
3. Test each configured tool and its authorization/failure behavior against the
   production endpoint. Never put credentials in the archive.
4. Resolve scanner findings and provide current exact-candidate evidence.
5. Submit only after the release owner authorizes the listing and required attestations.

Official references:

- https://developers.openai.com/plugins/build/plugins
- https://developers.openai.com/plugins/deploy/submission
- https://developers.openai.com/plugins/plugin-guidelines

No directory submission or publication has occurred for the current 0.4.0 source.
Approval and safe runtime behavior are not guaranteed by a local schema check.
