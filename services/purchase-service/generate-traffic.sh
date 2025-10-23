#!/bin/bash

echo "Generating traffic to purchase service..."
echo "Press Ctrl+C to stop"

while true; do
    # Health check
    curl -s http://localhost:3000/health > /dev/null
    curl -s http://localhost:3000/echo/hi > /dev/null
    curl -s http://localhost:3000/echo/yoyoyo > /dev/null

    # Metrics endpoint
    curl -s http://localhost:3000/metrics > /dev/null

    # Add more endpoints here if you have them
    # curl -s http://localhost:3000/api/purchases > /dev/null

    sleep 0.5
done
