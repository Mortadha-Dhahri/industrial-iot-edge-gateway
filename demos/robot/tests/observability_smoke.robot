*** Settings ***
Documentation       Monitoring and observability smoke test.
Resource            ../resources/common.robot
Suite Setup         Initialize Demo

*** Test Cases ***
Metrics Prometheus And Grafana Are Available
    Verify Compose Services Running    gateway    prometheus    grafana

    Verify Prometheus Metrics

    ${prom}=    Verify HTTP Endpoint    http://127.0.0.1:9090/-/healthy
    ${grafana}=    Verify HTTP Endpoint    http://127.0.0.1:3000/api/health

    Should Contain    ${grafana}    database

    Log To Console    PASS: gateway metrics, Prometheus and Grafana are available.
