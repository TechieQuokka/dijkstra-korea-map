# Dijkstra Korea Map

Rust로 구현한 다익스트라 최단 경로 알고리즘 (한국 도로망)

## 기술 스택

- Rust + Tokio (async)
- PostgreSQL + PostGIS
- OSM (OpenStreetMap) 데이터

## 성능

| 거리 | 탐색 시간 |
|------|----------|
| 2 km | ~5ms |
| 10 km | ~130ms |
| 30 km | ~450ms |

## 사용법

```bash
# 경로 찾기
cargo run --release -- fast --start <시작노드ID> --end <끝노드ID>

# 노드 검색
cargo run --release -- search --name "강남역"

# 랜덤 테스트
cargo run --release -- test --count 5
```

## 출력 예시

```
=== Path Result ===
Total distance: 10814.31 m (10.81 km)
Path length: 260 nodes
Search time: 139ms

=== Route Details ===
 1. 출발지 (시작)
    → 논현로 진입
 9. 도산대로 으로 진입
17. 한남대로 으로 진입
19. 남산1호터널 경유
23. 남대문로 으로 진입
27. 도착지 (도착)
```

## 프로젝트 구조

```
src/
├── algorithm/    # 다익스트라 알고리즘
├── graph/        # 그래프 캐시 및 프리로딩
├── db/           # PostgreSQL 연결
└── models/       # 데이터 모델
```
