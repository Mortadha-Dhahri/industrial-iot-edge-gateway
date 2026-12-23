*** Settings ***
Documentation       Complete visual end-to-end demonstration of the industrial IoT edge gateway.
Resource            ../resources/common.robot
Suite Setup         Initialize Demo
Suite Teardown      Close All Demo Terminals

*** Test Cases ***
Industrial IoT Edge Gateway - Complete E2E Demonstration
    [Documentation]    Runs all demonstrations in one ordered Robot Framework test.
    Demonstrate Infrastructure
    Demonstrate Modbus Acquisition
    Demonstrate MQTT Broker And Publication
    Demonstrate OPC UA Interoperability
    Demonstrate SQLite Persistence
    Demonstrate Monitoring And Observability
    Demonstrate Alerting Readiness
    Show Scene Summary    DEMO COMPLETE    End-to-end demonstration completed successfully.

*** Keywords ***
Demonstrate Infrastructure
    Show Scene Summary    SCENE 01 - INFRASTRUCTURE    Showing the running Docker Compose stack and service topology.
    ${services}=    Verify Compose Services Running
    Log To Console    ${services}
    Show Terminal    SCENE 01 - DOCKER COMPOSE SERVICES    sg docker -c "docker compose ps"
    Close Scene Terminals

Demonstrate Modbus Acquisition
    Verify Compose Services Running    simulator    gateway
    Show Scene Summary    SCENE 02 - MODBUS ACQUISITION    The simulator generates Modbus values; the Rust gateway reads and processes them.
    Show Terminal    SCENE 02 - MODBUS SIMULATOR LOGS    sg docker -c "docker compose logs -f --tail=12 simulator"
    Show Terminal    SCENE 02 - RUST GATEWAY LOGS    sg docker -c "docker compose logs -f --tail=18 gateway"
    Sleep    8s
    Verify Gateway Acquisition Logs    45s
    Close Scene Terminals

Demonstrate MQTT Broker And Publication
    Verify Compose Services Running    gateway    mosquitto
    Show Scene Summary    SCENE 03 - MQTT DATA FLOW    The gateway publishes sensor messages to Mosquitto; an independent subscriber consumes those brokered messages.
    Show Terminal    SCENE 03A - MOSQUITTO BROKER LOGS    sg docker -c "docker compose logs -f --tail=20 mosquitto"
    Show Terminal    SCENE 03B - GATEWAY PUBLISHER LOGS    sg docker -c "docker compose logs -f --tail=15 gateway"
    Show Terminal    SCENE 03C - MQTT SUBSCRIBER    sg docker -c "docker compose exec -T mosquitto mosquitto_sub -v -h localhost -t 'industrial/sensors/#'"
    Sleep    5s
    Verify MQTT Sensor Stream    9
    Close Scene Terminals

Demonstrate OPC UA Interoperability
    Verify Compose Services Running    gateway
    Show Scene Summary    SCENE 04 - OPC UA    The gateway exposes its sensor values as OPC UA nodes for external industrial clients.
    Show Terminal    SCENE 04A - GATEWAY OPC UA SERVER LOGS    sg docker -c "docker compose logs -f --tail=20 gateway"
    Show Terminal    SCENE 04B - OPC UA CLIENT READS    demos/robot/.venv/bin/python demos/robot/resources/opcua_demo_reader.py
    Sleep    3s
    Verify OPC UA Sensor Nodes
    Close Scene Terminals

Demonstrate SQLite Persistence
    Verify Compose Services Running    gateway
    Show Scene Summary    SCENE 05 - SQLITE PERSISTENCE    The gateway persists acquired measurements in its SQLite database.
    Show Terminal    SCENE 05A - DATABASE FILE IN GATEWAY    sg docker -c "docker compose exec -T gateway sh -lc 'ls -lh /data/gateway.db'"
    Show Terminal    SCENE 05B - SQLITE TABLES AND RECENT ROWS    sg docker -c 'docker compose exec -T gateway cat /data/gateway.db' > /tmp/gateway-demo.db && demos/robot/.venv/bin/python demos/robot/resources/sqlite_demo_reader.py
    Sleep    3s
    Verify Database And Show Contents
    Close Scene Terminals

Demonstrate Monitoring And Observability
    Verify Compose Services Running    gateway    prometheus    grafana
    Show Scene Summary    SCENE 06 - OBSERVABILITY    Gateway metrics are scraped by Prometheus and presented through Grafana.
    Show Terminal    SCENE 06A - LIVE GATEWAY METRICS    curl -fsS http://127.0.0.1:9000/metrics
    Show Terminal    SCENE 06B - PROMETHEUS SERVICE LOGS    sg docker -c "docker compose logs -f --tail=15 prometheus"
    Show Terminal    SCENE 06C - GRAFANA SERVICE LOGS    sg docker -c "docker compose logs -f --tail=15 grafana"
    Verify Prometheus Metrics
    ${prom}=    Verify HTTP Endpoint    http://127.0.0.1:9090/-/healthy
    ${grafana}=    Verify HTTP Endpoint    http://127.0.0.1:3000/api/health
    Should Contain    ${grafana}    database
    Open Browser    http://127.0.0.1:9090/graph
    Open Browser    http://127.0.0.1:3000
    Close Scene Terminals

Demonstrate Alerting Readiness
    Verify Compose Services Running
    ...    simulator
    ...    gateway
    ...    prometheus
    ...    alertmanager
    ...    discord-relay

    Show Scene Summary
    ...    SCENE 07 - LIVE TEMPERATURE ALERTING
    ...    Demonstrating the complete alerting pipeline: simulator, gateway, Prometheus, Alertmanager and Discord.

    Show Terminal
    ...    SCENE 07A - SIMULATOR CONTROL PANEL API
    ...    watch -n 2 'curl -fsS http://127.0.0.1:8080/api/state'

    Show Terminal
    ...    SCENE 07B - PROMETHEUS ALERT RULES
    ...    curl -fsS http://127.0.0.1:9090/api/v1/rules

    Show Terminal
    ...    SCENE 07C - ALERTMANAGER
    ...    watch -n 3 'curl -fsS http://127.0.0.1:9093/api/v2/alerts'

    Show Terminal
    ...    SCENE 07D - DISCORD WEBHOOK DELIVERY
    ...    sg docker -c "docker compose logs -f --tail=10 discord-relay"

    Open Browser    http://127.0.0.1:8080

    Log To Console    \n===== PHASE 1: NORMAL OPERATION =====
    Run Alerting Demo    set-temperature    25
    Run Alerting Demo    wait-normal

    Log To Console    \n===== PHASE 2: TRIGGER HIGH TEMPERATURE =====
    Run Discord Delivery Demo    mark
    Run Alerting Demo    set-temperature    90
    Run Alerting Demo    wait-firing

    Log To Console    \n===== PHASE 3: ALERTMANAGER DELIVERY =====
    Run Alerting Demo    wait-alertmanager

    Log To Console    \n===== PHASE 4: DISCORD NOTIFICATION =====
    Run Discord Delivery Demo    wait    FIRING

    Log To Console    \n===== PHASE 5: RESTORE NORMAL OPERATION =====
    Run Discord Delivery Demo    mark
    Run Alerting Demo    set-temperature    25
    Run Alerting Demo    wait-normal
    Run Alerting Demo    wait-resolved

    Log To Console    \n===== PHASE 6: DISCORD RECOVERY NOTIFICATION =====
    Run Discord Delivery Demo    wait    RESOLVED

    Log To Console
    ...    \nPASS: Complete alerting pipeline verified, including firing, Discord delivery and recovery.

    Close Scene Terminals