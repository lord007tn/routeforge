# Security policy

## Reporting a vulnerability

Please report vulnerabilities privately through GitHub's
[private vulnerability reporting](https://docs.github.com/en/code-security/security-advisories/guidance-on-reporting-and-writing-information-about-vulnerabilities/privately-reporting-a-security-vulnerability)
("Report a vulnerability" on the repository's Security tab), not in a public issue.
Include the affected version, a reproduction and the impact you expect. You will
get an acknowledgement, and a fix or mitigation plan once the report is confirmed.

## Scope

RouteForge parses untrusted JSON requests. In scope are crashes, unbounded memory
or time on small inputs, panics reachable from valid or invalid input, and any
case where a published plan violates a constraint of its request (the verifier
should make that impossible, so a counterexample is a security bug for anyone
dispatching vehicles from the output).

The engine has no network access, authentication or storage of its own. A host
that serves it over a network is responsible for authentication, tenant
isolation, quotas, input size limits and durable revision handling; see
[INTEGRATION.md](engines/routeforge-v3/INTEGRATION.md) and
[LIVE.md](engines/routeforge-v3/LIVE.md).

## Supported versions

Security fixes go to the latest release on the default branch.
