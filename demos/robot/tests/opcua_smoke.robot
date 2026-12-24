*** Settings ***
Documentation       OPC UA interoperability smoke test.
Resource            ../resources/common.robot
Suite Setup         Initialize Demo

*** Test Cases ***
All OPC UA Sensor Nodes Are Readable
    Verify Compose Services Running    gateway
    Verify OPC UA Sensor Nodes
    Log To Console    PASS: all OPC UA sensor nodes are readable.
