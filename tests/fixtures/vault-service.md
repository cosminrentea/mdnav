---
type: reference
topic: persistence
last_updated: 2026-05-02
---

# Order Persistence Service

## What This Service Does

Consumes order data from SQS queues and persists it into a document database.
After persistence, publishes change events to a stream for downstream consumers.

In one sentence: SQS to datastore + event publishing.

## Architecture

```
SQS Queues --> JmsListener --> Processor --> Datastore
                                         --> EventProducer
```

### Queue Configuration

| Queue | Entity Type | Tier |
|-------|------------|------|
| catalog-items-t1 | attributes | 1 |
| catalog-items-t2 | attributes | 2 |
| catalog-prices-t1 | prices | 1 |
| catalog-prices-t2 | prices | 2 |

### Datastore Collections

- `catalogItems` -- main product data
- `catalogPrices` -- pricing information
- `catalogVariants` -- variant configurations

## Deployment

Deployed on both old hosts and new platform.

### Environment Variables

```yaml
MONGO_URI: datastore://...
SQS_ENDPOINT: https://sqs.us-east-1.amazonaws.com
STREAM_BOOTSTRAP: stream.example.com:443
```

## Troubleshooting

### High SQS Backlog

Check consumer health via `/actuator/health` endpoint.
Monitor `sqs.messages.received` counter in dashboards.

### Datastore Timeout

Verify connection pool settings:
- `maxPoolSize`: 50 (default)
- `connectTimeoutMS`: 10000
