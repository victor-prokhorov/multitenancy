# Grafana Setup Guide

## Step 1: Access Grafana

Open your browser and go to: **http://localhost:3001**

Login with:
- Username: `admin`
- Password: `admin`

(You may be prompted to change the password - you can skip this)

## Step 2: Add Prometheus Data Source

1. Click on **"Connections"** or the gear icon (⚙️) in the left sidebar
2. Click **"Data sources"**
3. Click **"Add data source"**
4. Select **"Prometheus"**
5. Configure:
   - **Name**: `prometheus` (must be exactly this)
   - **URL**: `http://purchase-prometheus:9090`
   - Leave everything else as default
6. Click **"Save & Test"** at the bottom
7. You should see a green message: "Successfully queried the Prometheus API"

## Step 3: Import the Dashboard

1. Click on **"Dashboards"** in the left sidebar (or the + icon)
2. Click **"Import"**
3. Click **"Upload JSON file"**
4. Navigate to and select: `/home/victorprokhorov/multitenancy/services/purchase-service/monitoring/simple-dashboard.json`
5. On the import screen:
   - The dashboard will be named "Purchase Service - Simple Monitoring"
   - For the Prometheus data source dropdown, select **"prometheus"** (the one you just created)
6. Click **"Import"**

## Step 4: Generate Traffic

Open a terminal and run:

```bash
cd /home/victorprokhorov/multitenancy/services/purchase-service
./generate-traffic.sh
```

This will continuously hit your `/health` endpoint and you should see the graphs update!

## What You'll See

The dashboard has 4 panels:

1. **Health Check Counter** - Line graph showing total health checks over time
2. **Total Health Checks** - Big number showing the current total
3. **Health Check Rate** - Shows requests per second over time
4. **Current Request Rate** - Gauge showing current req/sec

The dashboard auto-refreshes every 5 seconds and shows the last 5 minutes of data.

## Troubleshooting

### Dashboard shows "No Data"

1. Check Prometheus is scraping:
   ```bash
   curl http://localhost:9090/api/v1/targets
   ```
   Both targets should show `"health": "up"`

2. Check metrics are available:
   ```bash
   curl http://localhost:3000/metrics
   ```
   You should see `health_check_total`

3. Generate some traffic:
   ```bash
   ./generate-traffic.sh
   ```

### Data source connection fails

- Make sure you used `http://purchase-prometheus:9090` as the URL (not `localhost:9090`)
- This uses Docker's internal network name

### Still not working?

Check the Prometheus container can reach your service:
```bash
podman exec purchase-prometheus wget -O- http://host.containers.internal:3000/metrics
```
