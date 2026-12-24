*** Settings ***
Documentation       SQLite persistence smoke test.
Resource            ../resources/common.robot
Suite Setup         Initialize Demo

*** Test Cases ***
Measurements Persisted In SQLite
    Verify Compose Services Running    gateway
    Verify Database And Show Contents
    Log To Console    PASS: gateway measurements are persisted in SQLite.
