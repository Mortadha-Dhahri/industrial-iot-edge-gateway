*** Settings ***
Documentation       Gateway failure detection, alerting and recovery test.
Resource            ../resources/common.robot
Suite Setup         Initialize Demo
Suite Teardown      Restore Gateway

*** Test Cases ***
Gateway Failure Triggers Alert And Recovery Resolves It
    Verify Compose Services Running    gateway    prometheus    alertmanager

    Log To Console    \n===== INJECTING GATEWAY FAILURE =====

    ${stop}=    Run Compose    docker compose stop gateway
    Should Be Equal As Integers    ${stop.rc}    0

    Log To Console    \n===== VERIFYING PROMETHEUS ALERT =====

    Run Alerting Demo    wait-gateway-down    --timeout    90
    Run Alerting Demo    wait-gateway-alertmanager    --timeout    60

    Log To Console    \n===== RESTORING GATEWAY =====

    ${start}=    Run Compose    docker compose start gateway
    Should Be Equal As Integers    ${start.rc}    0

    Wait Until Keyword Succeeds    90s    3s
    ...    Verify Compose Services Running    gateway

    Log To Console    \n===== VERIFYING TELEMETRY RECOVERY =====

    Wait Until Keyword Succeeds    60s    5s
    ...    Verify Gateway Acquisition Logs    20s

    Verify MQTT Sensor Stream    9

    Log To Console    \n===== VERIFYING ALERT RESOLUTION =====

    Run Alerting Demo    wait-gateway-resolved    --timeout    90

    Log To Console    PASS: GatewayDown alert fired, reached Alertmanager, and resolved after recovery.

*** Keywords ***
Restore Gateway
    Log To Console    \n===== SAFETY CLEANUP: RESTORING GATEWAY =====
    ${result}=    Run Compose    docker compose start gateway
    Should Be Equal As Integers    ${result.rc}    0