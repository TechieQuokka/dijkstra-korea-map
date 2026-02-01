# Database Schema - osm_korea

## Overview

| Table | Rows | Size | Description |
|-------|------|------|-------------|
| nodes | 36,180,588 | 5,603 MB | OSM 노드 (좌표점) |
| ways | 1,702,430 | 1,683 MB | OSM 도로 |
| edges | 17,280,910 | 2,030 MB | 전처리된 간선 (다익스트라용) |
| **Total** | - | **~9.3 GB** | - |

---

## Tables

### nodes

```sql
CREATE TABLE nodes (
    osm_id      BIGINT PRIMARY KEY,
    geom        GEOMETRY(Point, 4326) NOT NULL,
    tags        JSONB,
    created_at  TIMESTAMP DEFAULT now()
);

-- Indexes
CREATE INDEX idx_nodes_geom ON nodes USING gist (geom);
CREATE INDEX idx_nodes_tags ON nodes USING gin (tags);
CREATE INDEX idx_nodes_name ON nodes ((tags->>'name'))
    WHERE (tags->>'name') IS NOT NULL;
```

**Sample Data:**
```
osm_id      | geom                              | tags
------------+-----------------------------------+------
4644802962  | POINT(127.339 34.724)             | null
9179644281  | POINT(127.135 37.437)             | null
```

---

### ways

```sql
CREATE TABLE ways (
    osm_id      BIGINT PRIMARY KEY,
    node_ids    BIGINT[] NOT NULL,
    tags        JSONB,
    geom        GEOMETRY(LineString, 4326),
    created_at  TIMESTAMP DEFAULT now()
);

-- Indexes
CREATE INDEX idx_ways_geom ON ways USING gist (geom);
CREATE INDEX idx_ways_tags ON ways USING gin (tags);
CREATE INDEX idx_ways_node_ids ON ways USING gin (node_ids);
CREATE INDEX idx_ways_highway ON ways ((tags->>'highway'))
    WHERE (tags->>'highway') IS NOT NULL;
```

**Highway Distribution:**
| highway | count |
|---------|-------|
| service | 420,446 |
| residential | 349,222 |
| track | 257,887 |
| footway | 170,570 |
| unclassified | 97,900 |
| tertiary | 77,540 |
| path | 77,002 |
| secondary | 47,067 |
| primary | 33,125 |
| living_street | 25,327 |

---

### edges (Preprocessed)

```sql
CREATE TABLE edges AS
WITH expanded AS (
    SELECT
        osm_id AS way_id,
        node_ids,
        tags->>'highway' AS highway,
        tags->>'oneway' AS oneway,
        generate_subscripts(node_ids, 1) AS idx
    FROM ways
    WHERE tags->>'highway' IS NOT NULL
)
SELECT
    e.way_id,
    e.node_ids[e.idx] AS from_node,
    e.node_ids[e.idx + 1] AS to_node,
    e.highway,
    e.oneway,
    ST_Distance(n1.geom::geography, n2.geom::geography) AS distance_m
FROM expanded e
JOIN nodes n1 ON n1.osm_id = e.node_ids[e.idx]
JOIN nodes n2 ON n2.osm_id = e.node_ids[e.idx + 1]
WHERE e.idx < array_length(e.node_ids, 1);

-- Indexes
CREATE INDEX idx_edges_from_node ON edges(from_node);
CREATE INDEX idx_edges_to_node ON edges(to_node);
CREATE INDEX idx_edges_highway ON edges(highway);
```

**Statistics:**
| Metric | Value |
|--------|-------|
| Total edges | 17,280,910 |
| Unique from_nodes | 16,022,059 |
| Unique to_nodes | 16,245,928 |

**Sample Data:**
```
way_id       | from_node   | to_node     | highway | oneway | distance_m
-------------+-------------+-------------+---------+--------+------------
225400961978 | 12925756402 | 12925756403 | track   | null   | 23.85
834582066748 | 12990653624 | 12990653623 | track   | null   | 18.65
```

---

## Common Queries

### Get neighbors (for Dijkstra)

```sql
-- 양방향 도로 처리
SELECT to_node as neighbor, distance_m, highway
FROM edges
WHERE from_node = $1

UNION ALL

SELECT from_node as neighbor, distance_m, highway
FROM edges
WHERE to_node = $1
  AND (oneway IS NULL OR oneway != 'yes');
```

### Get node coordinates

```sql
SELECT osm_id, ST_X(geom) as lon, ST_Y(geom) as lat
FROM nodes
WHERE osm_id = $1;
```

### Filter by Seoul bounding box

```sql
SELECT e.*
FROM edges e
JOIN nodes n ON n.osm_id = e.from_node
WHERE n.geom && ST_MakeEnvelope(126.76, 37.41, 127.18, 37.70, 4326);
```

---

## Geographic Coverage

| Metric | Min | Max |
|--------|-----|-----|
| Longitude | 113.93° | 139.29° |
| Latitude | 22.10° | 43.11° |

Covers: Korean Peninsula + adjacent regions
