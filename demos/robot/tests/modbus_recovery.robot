*** Settings ***
Documentation       Modbus simulator outage and gateway recovery test.
Resource            ../resources/common.robot
Suite Setup         Initialize Demo
Suite Teardown      Restore Simulator

*** Test Cases ***
Gateway Recovers After Modbus Simulator Outage
    Verify Compose Services Running    gateway    simulator    mosquitto

    ${baseline}=    Run Compose    docker compose logs gateway
    ${baseline_failures}=    Get Count    ${baseline.stdout}    Reconnection failed
    ${baseline_successes}=    Get Count    ${baseline.stdout}    Modbus reconnection successful

    Log To Console    \n===== INJECTING MODBUS SIMULATOR OUTAGE =====

    ${stop}=    Run Compose    docker compose stop simulator
    Should Be Equal As Integers    ${stop.rc}    0

    Log To Console    \n===== VERIFYING GATEWAY DETECTS OUTAGE =====

    Wait Until Keyword Succeeds    45s    3s
    ...    Verify Modbus Failure Count Increased    ${baseline_failures}

    Log To Console    \n===== RESTORING MODBUS SIMULATOR =====

    ${start}=    Run Compose    docker compose start simulator
    Should Be Equal As Integers    ${start.rc}    0

    Wait Until Keyword Succeeds    60s    3s
    ...    Verify Compose Services Running    simulator

    Log To Console    \n===== VERIFYING MODBUS RECONNECTION =====

    Wait Until Keyword Succeeds    60s    3s
    ...    Verify Modbus Success Count Increased    ${baseline_successes}

    Log To Console    \n===== VERIFYING TELEMETRY RECOVERY =====

    Wait Until Keyword Succeeds    60s    5s
    ...    Verify Gateway Acquisition Logs    20s

    Verify MQTT Sensor Stream    9

    Log To Console    PASS: gateway recovered from Modbus simulator outage.

*** Keywords ***
Verify Modbus Failure Count Increased
    [Arguments]    ${baseline}
    ${logs}=    Run Compose    docker compose logs gateway
    ${current}=    Get Count    ${logs.stdout}    Reconnection failed
    Should Be True    ${current} > ${baseline}
    ...    Gateway did not log a Modbus reconnection failure.

Verify Modbus Success Count Increased
    [Arguments]    ${baseline}
    ${logs}=    Run Compose    docker compose logs gateway
    ${current}=    Get Count    ${logs.stdout}    Modbus reconnection successful
    Should Be True    ${current} > ${baseline}
    ...    Gateway did not successfully reconnect to the simulator.

Restore Simulator
    Log To Console    \n===== SAFETY CLEANUP: RESTORING SIMULATOR =====
    ${result}=    Run Compose    docker compose start simulator
    Should Be Equal As Integers    ${result.rc}    0