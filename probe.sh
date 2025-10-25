#!/bin/bash

# Probe script to test purchase-api deployments
# Tests both simple and full mode endpoints

set -e

# Configuration
BASE_URL="${BASE_URL:-http://15.237.51.140}"
SIMPLE_PATH="/simple"
FULL_PATH="/full"

# Colors for output
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Helper function to make requests and show results
probe() {
    local method=$1
    local path=$2
    local headers=$3
    local data=$4
    local description=$5

    echo -e "\n${YELLOW}Testing:${NC} $description"
    echo -e "${YELLOW}Request:${NC} $method $BASE_URL$path"

    if [ -n "$headers" ]; then
        echo -e "${YELLOW}Headers:${NC} $headers"
    fi

    if [ -n "$data" ]; then
        echo -e "${YELLOW}Data:${NC} $data"
    fi

    echo "---"

    if [ "$method" = "GET" ]; then
        if [ -n "$headers" ]; then
            response=$(eval curl -s -w "\"\\n%{http_code}\"" $headers "\"$BASE_URL$path\"")
        else
            response=$(curl -s -w "\n%{http_code}" "$BASE_URL$path")
        fi
    elif [ "$method" = "POST" ]; then
        if [ -n "$data" ]; then
            response=$(eval curl -s -w "\"\\n%{http_code}\"" -X POST $headers -H "\"Content-Type: application/json\"" -d "\"$data\"" "\"$BASE_URL$path\"")
        else
            response=$(eval curl -s -w "\"\\n%{http_code}\"" -X POST $headers "\"$BASE_URL$path\"")
        fi
    fi

    http_code=$(echo "$response" | tail -n1)
    body=$(echo "$response" | head -n-1)

    if [[ $http_code -ge 200 && $http_code -lt 300 ]]; then
        echo -e "${GREEN}✓ Success (HTTP $http_code)${NC}"
    else
        echo -e "${RED}✗ Failed (HTTP $http_code)${NC}"
    fi

    echo "$body" | jq '.' 2>/dev/null || echo "$body"
    echo "---"
}

echo "=========================================="
echo "Purchase API Probe Script"
echo "=========================================="
echo "Base URL: $BASE_URL"
echo ""

# ==========================================
# SIMPLE MODE TESTS (No Database)
# ==========================================
echo -e "\n${YELLOW}=========================================="
echo "SIMPLE MODE - No Database Required"
echo "==========================================${NC}"

probe "GET" "$SIMPLE_PATH/health" "" "" "Health check"

probe "GET" "$SIMPLE_PATH/echo/hello-world" "" "" "Echo endpoint with 'hello-world'"

probe "GET" "$SIMPLE_PATH/echo/testing-123" "" "" "Echo endpoint with 'testing-123'"

probe "GET" "$SIMPLE_PATH/metrics" "" "" "Prometheus metrics (first 20 lines)" | head -20

# ==========================================
# FULL MODE TESTS (With Database & Tenants)
# ==========================================
echo -e "\n${YELLOW}=========================================="
echo "FULL MODE - Database + Multi-tenancy"
echo "==========================================${NC}"

# ACME Corporation Tenant
echo -e "\n${YELLOW}--- ACME Corporation Tenant ---${NC}"

probe "GET" "$FULL_PATH/users" "-H 'Tenant-ID: acme_corporation'" "" "Get all users (ACME)"

probe "GET" "$FULL_PATH/items" "-H 'Tenant-ID: acme_corporation'" "" "Get all items (ACME)"

# Get first user ID for subsequent tests
echo -e "\n${YELLOW}Fetching user ID for purchase test...${NC}"
user_response=$(curl -s -H "Tenant-ID: acme_corporation" "$BASE_URL$FULL_PATH/users")
user_id=$(echo "$user_response" | jq -r '.[0].id // empty' 2>/dev/null)

if [ -n "$user_id" ]; then
    echo "Found user ID: $user_id"
    probe "GET" "$FULL_PATH/purchases/$user_id" "-H 'Tenant-ID: acme_corporation'" "" "Get purchases for user $user_id (ACME)"
else
    echo -e "${YELLOW}No users found in ACME tenant, skipping purchase test${NC}"
fi

# AJAX Corporation Tenant
echo -e "\n${YELLOW}--- AJAX Corporation Tenant ---${NC}"

probe "GET" "$FULL_PATH/users" "-H 'Tenant-ID: ajax_corporation'" "" "Get all users (AJAX)"

probe "GET" "$FULL_PATH/items" "-H 'Tenant-ID: ajax_corporation'" "" "Get all items (AJAX)"

# Test tenant isolation - AJAX shouldn't see ACME data
echo -e "\n${YELLOW}--- Testing Tenant Isolation ---${NC}"
if [ -n "$user_id" ]; then
    probe "GET" "$FULL_PATH/purchases/$user_id" "-H 'Tenant-ID: ajax_corporation'" "" "Try to access ACME user from AJAX tenant (should fail or return empty)"
fi

# Test missing tenant header
echo -e "\n${YELLOW}--- Testing Missing Tenant Header ---${NC}"
probe "GET" "$FULL_PATH/users" "" "" "Get users without Tenant-ID header (should fail)"

# ==========================================
# CREATE OPERATIONS (Optional)
# ==========================================
echo -e "\n${YELLOW}=========================================="
echo "CREATE OPERATIONS (Uncomment to test writes)"
echo "==========================================${NC}"

# Uncomment below to test creation endpoints

# IDEMPOTENCY_KEY=$(uuidgen)
# probe "POST" "$FULL_PATH/users" \
#     "-H 'Tenant-ID: acme_corporation'" \
#     '{"name": "Test User", "email": "test@acme.com"}' \
#     "Create new user (ACME)"

# probe "POST" "$FULL_PATH/items" \
#     "-H 'Tenant-ID: acme_corporation'" \
#     '{"name": "Test Item", "price": 99.99}' \
#     "Create new item (ACME)"

# if [ -n "$user_id" ]; then
#     item_response=$(curl -s -H "Tenant-ID: acme_corporation" "$BASE_URL$FULL_PATH/items")
#     item_id=$(echo "$item_response" | jq -r '.[0].id // empty' 2>/dev/null)
#
#     if [ -n "$item_id" ]; then
#         probe "POST" "$FULL_PATH/purchases" \
#             "-H 'Tenant-ID: acme_corporation' -H 'Idempotency-Key: $IDEMPOTENCY_KEY'" \
#             "{\"user_id\": \"$user_id\", \"item_id\": \"$item_id\", \"quantity\": 2}" \
#             "Create new purchase with idempotency key"
#
#         # Test idempotency - same request should return same result
#         probe "POST" "$FULL_PATH/purchases" \
#             "-H 'Tenant-ID: acme_corporation' -H 'Idempotency-Key: $IDEMPOTENCY_KEY'" \
#             "{\"user_id\": \"$user_id\", \"item_id\": \"$item_id\", \"quantity\": 2}" \
#             "Retry same purchase (idempotency test - should return cached response)"
#     fi
# fi

echo -e "\n${GREEN}=========================================="
echo "Probe complete!"
echo "==========================================${NC}"
