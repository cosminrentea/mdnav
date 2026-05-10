---
type: feedback
topic: testing
---

# Integration Tests Must Use Real DB

Integration tests must hit a real database, not mocks.

**Why:** Past incident where test/prod divergence hid a broken migration.

**How to apply:** Use TestContainers or LocalStack for integration tests. Reserve mocks for unit tests of business logic only.

## Examples

### Good

```java
@SpringBootTest
@Testcontainers
class PersistenceIT {
    @Container
    static PostgreSQLContainer db = new PostgreSQLContainer("postgres:16");
}
```

### Bad

```java
@MockBean
JdbcTemplate jdbcTemplate; // Never for integration tests
```
