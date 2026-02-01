-- ===========================================
-- OSM Korea: Edges 테이블 전처리 스크립트
-- ===========================================
-- 예상 소요 시간: 10-30분 (하드웨어에 따라 다름)
-- 예상 용량: 약 1.5GB
-- ===========================================

-- 1. 기존 테이블 삭제 (있으면)
DROP TABLE IF EXISTS edges;

-- 2. Edges 테이블 생성
-- ways의 node_ids 배열에서 인접 노드 쌍 추출 + 거리 계산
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
    ST_Distance(
        n1.geom::geography,
        n2.geom::geography
    ) AS distance_m
FROM expanded e
JOIN nodes n1 ON n1.osm_id = e.node_ids[e.idx]
JOIN nodes n2 ON n2.osm_id = e.node_ids[e.idx + 1]
WHERE e.idx < array_length(e.node_ids, 1);

-- 3. 진행 상황 확인
SELECT 'Edges created: ' || COUNT(*)::text AS status FROM edges;

-- 4. 인덱스 생성 (검색 성능 향상)
CREATE INDEX idx_edges_from_node ON edges(from_node);
CREATE INDEX idx_edges_to_node ON edges(to_node);
CREATE INDEX idx_edges_highway ON edges(highway);

-- 5. 통계 수집 (쿼리 최적화)
ANALYZE edges;

-- 6. 최종 확인
SELECT
    COUNT(*) AS total_edges,
    COUNT(DISTINCT from_node) AS unique_from_nodes,
    COUNT(DISTINCT to_node) AS unique_to_nodes,
    pg_size_pretty(pg_total_relation_size('edges')) AS table_size
FROM edges;

-- 7. 샘플 데이터 확인
SELECT * FROM edges LIMIT 5;
