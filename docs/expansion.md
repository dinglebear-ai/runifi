---
title: "What is still missing in runifi"
created: 2026-05-13
updated: 2027-01-02
status: active
---

# What is still missing in runifi

The aim is to cover as much of UniFi Network as possible, with one clearly named tool for
each thing and a steady command line. Everything goes through one list of capabilities.

runifi now covers UniFi's documented Network Integration API, and the internal controller
addresses that work at runtime. The everyday and combined tools, with the Wi-Fi and
device history, are there too. [API coverage](unifi_api_coverage.md) has the exact counts
and what is left out.

## What is left, and what to keep in mind

- A tool in the list doesn't prove that it works on every controller version, device,
  license or account.
- Some generated tools take a general `query` or `body` instead of separate fields. Use
  the separate fields where they exist, and follow the tool's own schema.
- UniFi can change its internal addresses at any time. Test against the controller
  versions you support, and write down what doesn't work.
- Only try the reading tools on hardware you were allowed to use, and keep the results.
  Changes and maintenance need a clear yes from the person who owns the network.
- Don't add calls to any address, endpoints that aren't in the list, handing out keys, or
  support for other UniFi apps without a separate design and proof.

Decide with the coverage page, the endpoint check and the tests, not with old plans.
