*** Settings ***
Documentation       Live temperature alerting smoke test.
Resource            ../resources/common.robot
Suite Setup         Initialize Demo
Suite Teardown      Close All Demo Terminals

*** Test Cases ***
Temperature Alerting And Recovery
    Verify Compose Services Running    simulator    gateway    prometheus    alertmanager    discord-relay

    Run Alerting Demo    set-temperature    25
    Run Alerting Demo    wait-normal

    Run Alerting Demo    set-temperature    90
    Run Alerting Demo    wait-firing

    Run Alerting Demo    wait-alertmanager

    Run Alerting Demo    set-temperature    25
    Run Alerting Demo    wait-normal
    Run Alerting Demo    wait-resolved