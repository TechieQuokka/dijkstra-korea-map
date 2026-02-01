# Dijkstra Algorithm for Korea Map - Architecture Design

## 1. Overview

### 1.1 Project Goal
Rust로 다익스트라 알고리즘을 구현하여 한국 도로망에서 최단 거리 경로를 탐색한다.

### 1.2 Core Decisions

| 항목 | 결정 |
|------|------|
| 알고리즘 | Dijkstra (Greedy, 최단 거리) |
| 언어 | Rust |
| 데이터 소스 | PostgreSQL (osm_korea) |
| 데이터 로딩 | 쿼리 기반 Lazy Loading |
| 테스트 범위 | 서울 (전국 대상, 테스트만 서울) |

---

## 2. System Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      CLI Application                        │
│                     (dijkstra_korea)                        │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │    main     │──│  dijkstra   │──│      db_client      │ │
│  │  (Entry)    │  │  (Algorithm)│  │  (PostgreSQL Pool)  │ │
│  └─────────────┘  └─────────────┘  └──────────┬──────────┘ │
│                                                │            │
│  ┌─────────────┐  ┌─────────────┐              │            │
│  │    graph    │  │    models   │              │            │
│  │ (Cache/ADJ) │  │(Node, Edge) │              │            │
│  └─────────────┘  └─────────────┘              │            │
│                                                │            │
└────────────────────────────────────────────────┼────────────┘
                                                 │
                                                 ▼
                                    ┌────────────────────────┐
                                    │   PostgreSQL Database  │
                                    │       (osm_korea)      │
                                    ├────────────────────────┤
                                    │  nodes   │  ways       │
                                    │  edges   │             │
                                    └────────────────────────┘
```

---

## 3. Database Schema

### 3.1 Tables

#### nodes
| Column | Type | Description |
|--------|------|-------------|
| osm_id | bigint (PK) | OSM 노드 고유 ID |
| geom | geometry(Point) | 좌표 (EPSG:4326) |
| tags | jsonb | 메타데이터 |
| created_at | timestamp | 생성 시간 |

#### ways
| Column | Type | Description |
|--------|------|-------------|
| osm_id | bigint (PK) | OSM way 고유 ID |
| node_ids | bigint[] | 노드 ID 배열 (순서 있음) |
| tags | jsonb | 도로 속성 (highway 등) |
| geom | geometry(LineString) | 도로 경로 |
| created_at | timestamp | 생성 시간 |

#### edges (전처리 생성)
| Column | Type | Description |
|--------|------|-------------|
| way_id | bigint | 원본 way ID |
| from_node | bigint | 출발 노드 ID |
| to_node | bigint | 도착 노드 ID |
| highway | text | 도로 등급 |
| oneway | text | 일방통행 여부 |
| distance_m | float8 | 거리 (미터) |

### 3.2 Indexes
```sql
-- edges 테이블 인덱스
idx_edges_from_node (from_node)  -- 인접 노드 조회용
idx_edges_to_node (to_node)      -- 역방향 조회용
idx_edges_highway (highway)       -- 도로 등급 필터용
```

---

## 4. Module Structure

```
src/
├── main.rs           # Entry point, CLI 처리
├── lib.rs            # 모듈 exports
├── db/
│   ├── mod.rs        # DB 모듈
│   ├── client.rs     # PostgreSQL 연결 풀
│   └── queries.rs    # SQL 쿼리 함수
├── graph/
│   ├── mod.rs        # Graph 모듈
│   ├── cache.rs      # 인접 노드 캐시
│   └── adjacency.rs  # 인접 리스트 관리
├── algorithm/
│   ├── mod.rs        # Algorithm 모듈
│   └── dijkstra.rs   # 다익스트라 구현
└── models/
    ├── mod.rs        # Models 모듈
    ├── node.rs       # Node 구조체
    └── edge.rs       # Edge 구조체
```

---

## 5. Data Structures

### 5.1 Core Types

```rust
/// 노드 ID (OSM ID)
pub type NodeId = i64;

/// 거리 (미터)
pub type Distance = f64;

/// 노드 정보
#[derive(Debug, Clone)]
pub struct Node {
    pub osm_id: NodeId,
    pub lat: f64,
    pub lon: f64,
}

/// 간선 정보
#[derive(Debug, Clone)]
pub struct Edge {
    pub from_node: NodeId,
    pub to_node: NodeId,
    pub distance_m: Distance,
    pub highway: String,
}

/// 다익스트라 상태
pub struct DijkstraState {
    /// 인접 노드 캐시 (DB 중복 조회 방지)
    pub adjacency_cache: HashMap<NodeId, Vec<(NodeId, Distance)>>,

    /// 방문 완료 노드
    pub visited: HashSet<NodeId>,

    /// 최단 거리
    pub distances: HashMap<NodeId, Distance>,

    /// 경로 추적 (이전 노드)
    pub predecessors: HashMap<NodeId, NodeId>,
}
```

### 5.2 Priority Queue Entry

```rust
/// Min-Heap용 엔트리 (거리 기준 정렬)
#[derive(Debug, Clone)]
pub struct QueueEntry {
    pub node_id: NodeId,
    pub distance: Distance,
}

impl Ord for QueueEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        // Min-Heap: 거리 작은 것이 우선
        other.distance.partial_cmp(&self.distance)
            .unwrap_or(Ordering::Equal)
    }
}
```

---

## 6. Algorithm Flow

### 6.1 Dijkstra Pseudocode

```
DIJKSTRA(start, end):
    distances[start] = 0
    priority_queue.push((0, start))

    WHILE priority_queue is not empty:
        (dist, current) = priority_queue.pop_min()

        IF current == end:
            RETURN reconstruct_path()

        IF current in visited:
            CONTINUE

        visited.add(current)

        // Lazy Loading: DB에서 인접 노드 조회
        neighbors = get_neighbors(current)  // DB Query

        FOR (neighbor, edge_distance) in neighbors:
            new_distance = dist + edge_distance

            IF new_distance < distances[neighbor]:
                distances[neighbor] = new_distance
                predecessors[neighbor] = current
                priority_queue.push((new_distance, neighbor))

    RETURN "No path found"
```

### 6.2 Neighbor Query

```sql
-- 양방향 도로 처리
SELECT to_node as neighbor, distance_m
FROM edges
WHERE from_node = $1
  AND (oneway IS NULL OR oneway != 'yes')

UNION

SELECT from_node as neighbor, distance_m
FROM edges
WHERE to_node = $1
  AND (oneway IS NULL OR oneway != 'yes');
```

---

## 7. Configuration

### 7.1 Database Connection

```rust
// .env 또는 환경변수
DATABASE_URL=postgresql://postgres:password@localhost:5432/osm_korea
```

### 7.2 Cargo.toml Dependencies

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
sqlx = { version = "0.7", features = ["runtime-tokio", "postgres"] }
dotenv = "0.15"
```

---

## 8. Testing Strategy

### 8.1 Seoul Bounding Box

```sql
-- 서울 범위 (대략)
-- 위도: 37.41 ~ 37.70
-- 경도: 126.76 ~ 127.18

SELECT COUNT(*) FROM edges e
JOIN nodes n ON n.osm_id = e.from_node
WHERE n.geom && ST_MakeEnvelope(126.76, 37.41, 127.18, 37.70, 4326);
```

### 8.2 Test Cases

| Test | Description |
|------|-------------|
| Unit | 자료구조, 우선순위 큐 동작 |
| Integration | DB 연결, 쿼리 정확성 |
| E2E | 서울 내 두 지점 간 최단 경로 |

---

## 9. Performance Considerations

### 9.1 Caching Strategy

```rust
// 이미 조회한 노드의 인접 정보 캐시
if let Some(neighbors) = self.adjacency_cache.get(&node_id) {
    return neighbors.clone();
}

let neighbors = db_client.get_neighbors(node_id).await?;
self.adjacency_cache.insert(node_id, neighbors.clone());
```

### 9.2 Connection Pooling

```rust
// sqlx 연결 풀 사용
let pool = PgPoolOptions::new()
    .max_connections(5)
    .connect(&database_url)
    .await?;
```

---

## 10. Future Enhancements

| Phase | Enhancement |
|-------|-------------|
| v1.1 | 도로 등급별 가중치 적용 |
| v1.2 | A* 알고리즘 추가 (휴리스틱) |
| v1.3 | GeoJSON 경로 출력 |
| v2.0 | 전국 범위 최적화 |
