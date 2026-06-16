# Production manifests (k8s) — placeholder

As described in design doc "7. Non-functional / Infra", the frontend static hosting / API workers / job workers are
intended to be deployed separately as individual images. This directory holds the production Kubernetes manifests
(Deployment / Service / HPA / Ingress / Secret references).

Expected layout (example):

- `namespace.yaml` — `ai-need-a-budget` namespace
- `api-deployment.yaml` / `api-service.yaml` / `api-hpa.yaml` — FastAPI (horizontal scaling)
- `worker-deployment.yaml` — parse job worker (queue consumer)
- `frontend-deployment.yaml` — WASM static hosting (nginx)
- `ingress.yaml` — TLS termination / routing
- External dependencies (PostgreSQL / Redis / Object Storage) are provided by managed services or separate manifests

CI/CD performs a staged deploy from staging→production via `.github/workflows/deploy.yml`.
