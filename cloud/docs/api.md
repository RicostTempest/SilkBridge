# Swagger Translation API

## Project

- `GET /api/projects` list projects
- `POST /api/projects` create project
- `GET /api/projects/{id}` get project
- `PUT /api/projects/{id}` update project
- `DELETE /api/projects/{id}` soft delete project

## Swagger Source

- `GET /api/projects/{projectId}/sources` list Swagger2 sources
- `POST /api/projects/{projectId}/sources` add Swagger2 source
- `PUT /api/projects/{projectId}/sources/{sourceId}` update source
- `DELETE /api/projects/{projectId}/sources/{sourceId}` soft delete source
- `POST /api/projects/{projectId}/sources/{sourceId}/preview` fetch and convert a single Swagger2 document
- `GET /api/projects/{projectId}/sources/{sourceId}/swagger2-json` get raw Swagger2 JSON by pulling the upstream document in real time
- `GET /api/projects/{projectId}/sources/{sourceId}/swagger3-json` get one source converted to OpenAPI3 from a real-time upstream pull
- `POST /api/projects/{projectId}/debug/request` proxy a JSON debug request through the backend

Merge request:

```json
{
  "token": "Bearer xxx",
  "tokenHeader": "Authorization",
  "sourceIds": [1]
}
```

JSON endpoints always pull the latest upstream Swagger document when called. `refresh=true` remains compatible but no longer changes behavior.

Debug proxy request:

```json
{
  "sourceId": 1,
  "method": "POST",
  "path": "/assessment/task/org/add",
  "query": {},
  "headers": {
    "Authorization": "Bearer xxx"
  },
  "body": "{\"name\":\"demo\"}"
}
```
