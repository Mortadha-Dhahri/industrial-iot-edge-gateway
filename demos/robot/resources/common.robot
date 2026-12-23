*** Settings ***
Documentation       Shared keywords for the industrial IoT end-to-end demo.
Library             Process
Library             OperatingSystem
Library             BuiltIn
Library             String
Library             Collections

*** Variables ***
${OPCUA_ENDPOINT}               opc.tcp://127.0.0.1:4840
${OPCUA_NAMESPACE_URI}          urn:industrial-iot:gateway:sensors
${DEMO_TERMINAL_HOLD}           3600
${DEMO_TERMINAL_PID_DIR}        /tmp/industrial-iot-demo

*** Keywords ***
Initialize Demo
    ${root}=    Normalize Path    ${CURDIR}/../../..
    Set Suite Variable    ${PROJECT_ROOT}    ${root}

    Create Directory    ${DEMO_TERMINAL_PID_DIR}
    ${empty}=    Create List
    Set Suite Variable    ${DEMO_TERMINAL_PID_FILES}    ${empty}

    Log To Console    \nProject root: ${PROJECT_ROOT}

Run Compose
    [Arguments]    ${compose_command}
    ${result}=    Run Process    sg    docker    -c    ${compose_command}    cwd=${PROJECT_ROOT}
    RETURN    ${result}

Verify Compose Services Running
    [Arguments]    @{required_services}
    ${result}=    Run Compose    docker compose ps --status running --services
    Should Be Equal As Integers    ${result.rc}    0    Docker Compose query failed: ${result.stderr}
    FOR    ${service}    IN    @{required_services}
        Should Contain    ${result.stdout}    ${service}    Service '${service}' is not running.
    END
    RETURN    ${result.stdout}

Show Terminal
    [Documentation]    Opens and tracks a demo terminal using its shell PID.
    [Arguments]    ${title}    ${command}

    ${index}=    Get Length    ${DEMO_TERMINAL_PID_FILES}
    ${pid_file}=    Set Variable    ${DEMO_TERMINAL_PID_DIR}/terminal-${index}.pid

    ${script}=    Catenate    SEPARATOR=\n
    ...    echo $$ > '${pid_file}'
    ...    cd '${PROJECT_ROOT}' || exit 1
    ...    printf '\\n================================================\\n'
    ...    printf '%s\\n' '${title}'
    ...    printf '================================================\\n'
    ...    ${command}
    ...    rc=$?
    ...    printf '\\nCommand exit code: %s\\n' "$rc"
    ...    printf 'Window remains open for the scene.\\n'
    ...    sleep ${DEMO_TERMINAL_HOLD}

    Start Process    gnome-terminal    --title    ${title}    --    bash    -lc    ${script}
    Append To List    ${DEMO_TERMINAL_PID_FILES}    ${pid_file}
    Sleep    2s

    File Should Exist    ${pid_file}    Terminal '${title}' did not start correctly.

Close Scene Terminals
    [Documentation]    Keeps scene output visible for ten seconds, then closes tracked terminals.
    Sleep    10s

    FOR    ${pid_file}    IN    @{DEMO_TERMINAL_PID_FILES}
        ${exists}=    Run Keyword And Return Status    File Should Exist    ${pid_file}
        IF    ${exists}
            ${pid}=    Get File    ${pid_file}
            ${pid}=    Strip String    ${pid}
            Run Process    kill    ${pid}
            Remove File    ${pid_file}
        END
    END

    ${empty}=    Create List
    Set Suite Variable    ${DEMO_TERMINAL_PID_FILES}    ${empty}

Close All Demo Terminals
    FOR    ${pid_file}    IN    @{DEMO_TERMINAL_PID_FILES}
        ${exists}=    Run Keyword And Return Status    File Should Exist    ${pid_file}
        IF    ${exists}
            ${pid}=    Get File    ${pid_file}
            ${pid}=    Strip String    ${pid}
            Run Process    kill    ${pid}
            Remove File    ${pid_file}
        END
    END

    ${empty}=    Create List
    Set Suite Variable    ${DEMO_TERMINAL_PID_FILES}    ${empty}


Open Browser
    [Arguments]    ${url}
    ${result}=    Run Process    xdg-open    ${url}
    Should Be Equal As Integers    ${result.rc}    0    Could not open browser URL: ${url}

Verify Gateway Acquisition Logs
    [Arguments]    ${since}=45s
    ${result}=    Run Compose    docker compose logs --since=${since} gateway
    Should Be Equal As Integers    ${result.rc}    0    Unable to read gateway logs: ${result.stderr}
    Should Contain    ${result.stdout}    Measurement received
    Log To Console    PASS: gateway is receiving Modbus measurements.

Verify MQTT Sensor Stream
    [Arguments]    ${message_count}=9
    ${command}=    Set Variable    docker compose exec -T mosquitto mosquitto_sub -v -h localhost -t 'industrial/sensors/#' -C ${message_count} -W 25
    ${result}=    Run Compose    ${command}
    Should Be Equal As Integers    ${result.rc}    0    MQTT subscription failed: ${result.stderr}
    Should Contain    ${result.stdout}    industrial/sensors/temperature
    Should Contain    ${result.stdout}    industrial/sensors/pressure
    Should Contain    ${result.stdout}    industrial/sensors/humidity
    Log To Console    PASS: subscriber received all three sensor topics.

Verify OPC UA Sensor Nodes
    ${result}=    Run Process
    ...    ${PROJECT_ROOT}/demos/robot/.venv/bin/python
    ...    ${PROJECT_ROOT}/demos/robot/resources/opcua_demo_reader.py
    ...    cwd=${PROJECT_ROOT}
    Should Be Equal As Integers    ${result.rc}    0    OPC UA browse/read failed: ${result.stderr}
    Should Contain    ${result.stdout}    Temperature:
    Should Contain    ${result.stdout}    Pressure:
    Should Contain    ${result.stdout}    Humidity:
    Log To Console    ${result.stdout}
    Log To Console    PASS: all OPC UA sensor nodes were browsed and read.

Verify Database And Show Contents
    ${copy}=    Run Process
    ...    sg    docker    -c
    ...    docker compose exec -T gateway cat /data/gateway.db
    ...    stdout=/tmp/gateway-demo.db
    ...    cwd=${PROJECT_ROOT}
    Should Be Equal As Integers    ${copy.rc}    0    Database extraction failed: ${copy.stderr}

    ${result}=    Run Process
    ...    ${PROJECT_ROOT}/demos/robot/.venv/bin/python
    ...    ${PROJECT_ROOT}/demos/robot/resources/sqlite_demo_reader.py
    ...    cwd=${PROJECT_ROOT}

    Should Be Equal As Integers    ${result.rc}    0    SQLite inspection failed: ${result.stderr}
    Should Contain    ${result.stdout}    measurements
    Log To Console    ${result.stdout}
    Log To Console    PASS: SQLite database inspected.

Verify Prometheus Metrics
    ${result}=    Run Process    curl    -fsS    http://127.0.0.1:9000/metrics
    Should Be Equal As Integers    ${result.rc}    0    Gateway metrics endpoint unavailable: ${result.stderr}
    Should Contain    ${result.stdout}    gateway_measurements_total
    Should Contain    ${result.stdout}    gateway_measurement_value
    Log To Console    PASS: gateway exposes measurement metrics.

Verify HTTP Endpoint
    [Arguments]    ${url}
    ${result}=    Run Process    curl    -fsS    ${url}
    Should Be Equal As Integers    ${result.rc}    0    Endpoint unavailable: ${url} | ${result.stderr}
    RETURN    ${result.stdout}

Show Scene Summary
    [Arguments]    ${scene}    ${message}
    Log To Console    \n================================================
    Log To Console    ${scene}
    Log To Console    ${message}
    Log To Console    =================================================

Run Alerting Demo
    [Documentation]    Executes an alerting scenario step and fails the test on error.
    [Arguments]    @{arguments}

    ${result}=    Run Process
    ...    ${PROJECT_ROOT}/demos/robot/.venv/bin/python
    ...    ${PROJECT_ROOT}/demos/robot/resources/alerting_demo.py
    ...    @{arguments}
    ...    cwd=${PROJECT_ROOT}
    ...    timeout=120s

    Log To Console    ${result.stdout}
    Should Be Equal As Integers
    ...    ${result.rc}
    ...    0
    ...    Alerting scenario failed: ${result.stderr}
Run Discord Delivery Demo
    [Arguments]    @{arguments}
    ${result}=    Run Process
    ...    ${PROJECT_ROOT}/demos/robot/.venv/bin/python
    ...    demos/robot/resources/discord_delivery_demo.py
    ...    @{arguments}
    ...    cwd=${PROJECT_ROOT}
    ...    timeout=120s
    ...    stdout=PIPE
    ...    stderr=STDOUT
    Log To Console    ${result.stdout}
    Should Be Equal As Integers    ${result.rc}    0