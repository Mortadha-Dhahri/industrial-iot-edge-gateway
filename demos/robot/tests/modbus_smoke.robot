*** Settings ***
Documentation       Modbus acquisition smoke test.
Resource            ../resources/common.robot
Suite Setup         Initialize Demo

*** Test Cases ***
Gateway Receives Modbus Measurements
    Verify Compose Services Running    simulator    gateway
    Verify Gateway Acquisition Logs    45s
    Log To Console    PASS: gateway is acquiring Modbus measurements.
