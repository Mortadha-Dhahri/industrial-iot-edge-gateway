*** Settings ***
Documentation       MQTT telemetry publication smoke test.
Resource            ../resources/common.robot
Suite Setup         Initialize Demo

*** Test Cases ***
All Sensor Topics Receive Telemetry
    Verify Compose Services Running    gateway    mosquitto
    Verify MQTT Sensor Stream    9
    Log To Console    PASS: all three MQTT sensor topics receive telemetry.
