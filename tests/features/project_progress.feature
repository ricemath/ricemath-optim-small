Feature: Factory progress block in README
  Scenario: README refresh uses ordinary project tasks
    Given README.md contains exactly one factory-progress marker pair
    When the README refresh task is authored and reviewed
    Then only the block between the markers in README.md changes
    And no direct push to the development branch occurs
    And the tests run under one minute with no whole-board or logfile reads and no Petri net change
