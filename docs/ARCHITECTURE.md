# Neighborhood Architecture

## Client and service

Serve a responsive, installable React web app and Rust API. Use shared typed contracts and PostgreSQL for durable state. The API owns validation, scope checks and transactions. The service worker supports the app shell and permitted push delivery. Authoritative changes require a reachable service.

## Identity and domain boundaries

RSAuth owns sign-in, sessions and tenant account administration. Community roles and dated household membership are separate grants. Evaluate the live account, job assignment and relevant household before touching data. Keep gate operations distinct from billing and resident privileges. Use the same absent response for unauthorized and nonexistent private records.

Households and floor areas drive a billing snapshot. Reservation and pass changes enter checked transactions so overlapping actions have a consistent outcome. Help tickets have ownership and assignment, and gate events distinguish a pass or resident decision from physical entry and departure. Keep a durable notification record for authorized recipients, then deliver live updates and optional push without broadening the recipient set.

## Privacy and optional services

Encrypt direct messages on the client and store sealed conversation messages on the service. Distribute access only to the involved clients and handle key changes explicitly. Other community operations require service-visible data. PostgreSQL fields are readable to an operator with database access. Search reads only caller-visible records. When configured, the administration assistant uses allowed read tools under the caller's authority, excludes encrypted conversations and cannot make changes.
