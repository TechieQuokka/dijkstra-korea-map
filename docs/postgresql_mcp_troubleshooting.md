# PostgreSQL MCP 연결 문제 해결 기록

## 문제 상황
PostgreSQL MCP로 `osm_korea` 데이터베이스 연결 시 인증 실패 오류 발생

```
MCP error -32603: password authentication failed for user "postgres"
```

## 원인
기존 MCP 설정이 다른 데이터베이스/비밀번호로 되어 있었음

| 항목 | 기존 (잘못됨) | 올바른 설정 |
|------|--------------|-------------|
| 비밀번호 | `password` | `2147483647` |
| 데이터베이스 | `chat_db` | `osm_korea` |

## 해결 과정

### 1. 기존 설정 확인
```bash
claude mcp list
```
결과: `postgres: ... postgresql://postgres:password@localhost:5432/chat_db`

### 2. 기존 MCP 제거
```bash
claude mcp remove postgres -s user
```

### 3. 올바른 설정으로 재등록
```bash
claude mcp add -s user postgres -- npx -y @modelcontextprotocol/server-postgres "postgresql://postgres:2147483647@localhost:5432/osm_korea"
```

### 4. 연결 테스트 (직접 psql)
```bash
PGPASSWORD=2147483647 "/c/Program Files/PostgreSQL/17/bin/psql.exe" -U postgres -d osm_korea -c "\dt"
```

## 주의사항
- MCP 설정 변경 후 **현재 세션에는 즉시 반영되지 않음**
- 새 Claude Code 세션을 시작해야 변경된 설정 적용
- 설정 파일 위치: `C:\Users\{사용자명}\.claude.json`

## osm_korea 데이터베이스 구조

| 테이블 | 레코드 수 | 용도 |
|--------|-----------|------|
| nodes | 36,211,792 | 좌표 포인트 |
| ways | 1,702,430 | 도로/경로 |
| spatial_ref_sys | - | 좌표계 참조 |
