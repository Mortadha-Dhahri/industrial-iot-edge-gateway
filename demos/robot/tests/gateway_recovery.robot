*** Settings ***
Documentation       Gateway restart and recovery resilience test.
Resource            ../resources/common.robot
Suite Setup         Initialize Demo

*** Test Cases ***
Gateway Restarts And Resumes Data Acquisition
    Verify Compose Services Running    gateway    simulator    mosquitto

    Verify Gateway Acquisition Logs    30s

    Log To Console    \n===== INJECTING GATEWAY RESTART =====

    ${restart}=    Run Compose    docker compose restart gateway
    Should Be Equal As Integers    ${restart.rc}    0
    ...    Gateway restart failed: ${restart.stderr}

    Wait Until Keyword Succeeds    60s    3s
    ...    Verify Compose Services Running    gateway

    Log To Console    \n===== VERIFYING ACQUISITION RECOVERY =====

    Wait Until Keyword Succeeds    60s    5s
    ...    Verify Gateway Acquisition Logs    30s

    Log To Console    \n===== VERIFYING MQTT RECOVERY =====

    Verify MQTT Sensor Stream    9

    Log To Console    PASS: gateway restarted and resumed telemetry acquisition and MQTT publication.
