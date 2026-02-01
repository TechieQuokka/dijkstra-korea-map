# Data Flow - Dijkstra Algorithm

## 1. High-Level Flow

```
┌──────────┐     ┌──────────┐     ┌──────────┐     ┌──────────┐
│  INPUT   │────▶│ DIJKSTRA │────▶│  OUTPUT  │────▶│ DISPLAY  │
│start, end│     │Algorithm │     │  Path    │     │  Result  │
└──────────┘     └────┬─────┘     └──────────┘     └──────────┘
                      │
                      ▼ (Lazy Query)
                ┌──────────┐
                │ Database │
                │ (edges)  │
                └──────────┘
```

---

## 2. Dijkstra Execution Flow

```
START
  │
  ▼
┌─────────────────────────────────┐
│ 1. Initialize                   │
│    distances[start] = 0         │
│    pq.push((0, start))          │
└─────────────────────────────────┘
  │
  ▼
┌─────────────────────────────────┐
│ 2. Pop min from priority queue  │◀─────────────────────┐
│    (dist, current) = pq.pop()   │                      │
└─────────────────────────────────┘                      │
  │                                                      │
  ▼                                                      │
┌─────────────────────────────────┐                      │
│ 3. Check if destination         │                      │
│    current == end?              │                      │
└─────────────────────────────────┘                      │
  │ No                    │ Yes                          │
  ▼                       ▼                              │
┌───────────────┐   ┌─────────────┐                      │
│ 4. Skip if    │   │ RETURN PATH │                      │
│    visited?   │   └─────────────┘                      │
└───────────────┘                                        │
  │ No                                                   │
  ▼                                                      │
┌─────────────────────────────────┐                      │
│ 5. Mark visited                 │                      │
│    visited.insert(current)      │                      │
└─────────────────────────────────┘                      │
  │                                                      │
  ▼                                                      │
┌─────────────────────────────────┐                      │
│ 6. Get neighbors                │                      │
│    (DB Query or Cache)          │                      │
│    ┌─────────────────────────┐  │                      │
│    │ SELECT to_node,         │  │                      │
│    │        distance_m       │  │                      │
│    │ FROM edges              │  │                      │
│    │ WHERE from_node = $1    │  │                      │
│    └─────────────────────────┘  │                      │
└─────────────────────────────────┘                      │
  │                                                      │
  ▼                                                      │
┌─────────────────────────────────┐                      │
│ 7. For each neighbor:           │                      │
│    new_dist = dist + edge_dist  │                      │
│                                 │                      │
│    if new_dist < distances[n]:  │                      │
│      distances[n] = new_dist    │                      │
│      predecessors[n] = current  │                      │
│      pq.push((new_dist, n))     │                      │
└─────────────────────────────────┘                      │
  │                                                      │
  └──────────────────────────────────────────────────────┘
```

---

## 3. Database Query Pattern

### 3.1 Neighbor Query (per node visit)

```
┌─────────────────┐
│ Current Node: A │
└────────┬────────┘
         │
         ▼
┌─────────────────────────────────────┐
│ Query: Get all edges from node A    │
│                                     │
│ SELECT to_node, distance_m          │
│ FROM edges                          │
│ WHERE from_node = A                 │
│                                     │
│ UNION ALL                           │
│                                     │
│ SELECT from_node, distance_m        │
│ FROM edges                          │
│ WHERE to_node = A                   │
│   AND oneway IS NULL                │
└─────────────────────────────────────┘
         │
         ▼
┌─────────────────────────────────────┐
│ Result:                             │
│   [(B, 100m), (C, 150m), (D, 80m)]  │
└─────────────────────────────────────┘
```

### 3.2 Caching Strategy

```
┌──────────────────────────────────────────────────────┐
│                  Adjacency Cache                     │
├──────────────────────────────────────────────────────┤
│  Node A: [(B, 100), (C, 150), (D, 80)]   ✓ cached   │
│  Node B: [(A, 100), (E, 200)]            ✓ cached   │
│  Node C: ???                              → DB query │
└──────────────────────────────────────────────────────┘

get_neighbors(node_id):
    IF node_id IN cache:
        RETURN cache[node_id]    // No DB query
    ELSE:
        result = DB.query(node_id)
        cache[node_id] = result
        RETURN result
```

---

## 4. Path Reconstruction

```
┌─────────────────────────────────────────────────────┐
│                 Predecessors Map                    │
├─────────────────────────────────────────────────────┤
│  B ← A  (B의 이전 노드는 A)                          │
│  C ← B  (C의 이전 노드는 B)                          │
│  D ← C  (D의 이전 노드는 C)                          │
│  E ← D  (E의 이전 노드는 D)                          │
└─────────────────────────────────────────────────────┘

Path from A to E:
  E → predecessors[E] = D
  D → predecessors[D] = C
  C → predecessors[C] = B
  B → predecessors[B] = A
  A (start)

Result: [A, B, C, D, E]
```

---

## 5. State Transitions

```
┌────────────────────────────────────────────────────────────┐
│ Initial State                                              │
├────────────────────────────────────────────────────────────┤
│ distances:    {start: 0}                                   │
│ visited:      {}                                           │
│ predecessors: {}                                           │
│ pq:           [(0, start)]                                 │
└────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌────────────────────────────────────────────────────────────┐
│ After visiting start (neighbors: B=100, C=150)             │
├────────────────────────────────────────────────────────────┤
│ distances:    {start: 0, B: 100, C: 150}                   │
│ visited:      {start}                                      │
│ predecessors: {B: start, C: start}                         │
│ pq:           [(100, B), (150, C)]                         │
└────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌────────────────────────────────────────────────────────────┐
│ After visiting B (neighbors: D=80)                         │
├────────────────────────────────────────────────────────────┤
│ distances:    {start: 0, B: 100, C: 150, D: 180}           │
│ visited:      {start, B}                                   │
│ predecessors: {B: start, C: start, D: B}                   │
│ pq:           [(150, C), (180, D)]                         │
└────────────────────────────────────────────────────────────┘
                              │
                              ▼
                            ...
```

---

## 6. Memory vs DB Trade-off

```
┌─────────────────────────────────────────────────────────────┐
│                    Trade-off Comparison                     │
├──────────────────────┬──────────────────────────────────────┤
│ Full Preload         │ Lazy Loading (Current Design)       │
├──────────────────────┼──────────────────────────────────────┤
│ Memory: ~2GB+        │ Memory: O(visited nodes)             │
│ Startup: Slow        │ Startup: Instant                     │
│ Query: None          │ Query: Per unvisited node            │
│ Scope: Limited       │ Scope: Full Korea                    │
└──────────────────────┴──────────────────────────────────────┘

For Korea-wide pathfinding with Dijkstra's greedy property,
Lazy Loading is the optimal choice.
```
