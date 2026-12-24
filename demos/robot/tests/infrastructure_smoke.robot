*** Settings ***
Documentation       Infrastructure services smoke test.
Resource            ../resources/common.robot
Suite Setup         Initialize Demo

*** Test Cases ***
All Infrastructure Services Running
    ${services}=    Verify Compose Services Running
    ...    simulator
    ...    discord-relay
    ...    alertmanager
    ...    mosquitto
    ...    gateway
    ...    prometheus
    ...    grafana

    Log To Console    ${services}
    Log To Console    PASS: all infrastructure services are running.
