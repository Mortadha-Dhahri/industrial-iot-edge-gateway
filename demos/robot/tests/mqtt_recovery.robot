*** Settings ***
Documentation       MQTT broker outage and gateway recovery test.
Resource            ../resources/common.robot
Suite Setup         Initialize Demo
Suite Teardown      Restore MQTT Broker

*** Test Cases ***
Gateway Recovers After MQTT Broker Restart
    Verify Compose Services Running    gateway    mosquitto

    ${baseline}=    Run Compose    docker compose logs gateway
    ${baseline_errors}=    Get Count    ${baseline.stdout}    MQTT connection error

    Log To Console    \n===== INJECTING MQTT BROKER OUTAGE =====

    ${stop}=    Run Compose    docker compose stop mosquitto
    Should Be Equal As Integers    ${stop.rc}    0

    Log To Console    \n===== VERIFYING MQTT CONNECTION FAILURE =====

    Wait Until Keyword Succeeds    45s    3s
    ...    Verify MQTT Error Count Increased    ${baseline_errors}

    Log To Console    \n===== RESTORING MQTT BROKER =====

    ${start}=    Run Compose    docker compose start mosquitto
    Should Be Equal As Integers    ${start.rc}    0

    Wait Until Keyword Succeeds    60s    3s
    ...    Verify Compose Services Running    mosquitto

    Log To Console    \n===== VERIFYING MQTT TELEMETRY RECOVERY =====

    Wait Until Keyword Succeeds    90s    5s
    ...    Verify MQTT Sensor Stream    9

    Log To Console    PASS: MQTT broker recovered and all sensor streams resumed.

*** Keywords ***
Verify MQTT Error Count Increased
    [Arguments]    ${baseline}
    ${logs}=    Run Compose    docker compose logs gateway
    ${current}=    Get Count    ${logs.stdout}    MQTT connection error
    Should Be True    ${current} > ${baseline}
    ...    Gateway did not detect the MQTT broker outage.

Restore MQTT Broker
    Log To Console    \n===== SAFETY CLEANUP: RESTORING MQTT BROKER =====
    ${result}=    Run Compose    docker compose start mosquitto
    Should Be Equal As Integers    ${result.rc}    0