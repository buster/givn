# Java/Maven quick start

Keep your JUnit unit tests and Spring integration tests in CI. A passing `@Test`
doesn't bind a scenario. Cucumber matches each step to an annotated Java method
in its glue package. Reuse existing bindings first; for missing ones, call the
same fixtures, clients and assertion helpers your tests use, not the test methods.

If the repository has no `givn/` directory, start with [Getting started](getting-started.md).
See the [workflow](workflow.md) for when Givn runs the change's scenarios and the
merged suite.

## Choose the first end-to-end boundary

For a Spring CSV importer, pick one public operation. Start the application with
an isolated test database, upload a CSV over HTTP and check the response and
what a client can retrieve afterward. For example, verify that an empty amount
is rejected and that `0` is stored as zero. Tag these scenarios `@e2e`.

A direct parser or service call belongs in the regular suite, as does a MockMvc
request that never reaches a listening server. Adding `@e2e` only selects a
runner; it doesn't start Spring or change what the steps exercise.

## 1. Add the Maven dependencies

Merge these entries into `pom.xml`. Keep your Spring Boot parent, JDK and
Surefire test patterns. If Boot manages JUnit, use its aligned Platform version
instead of pinning the suite separately.

```xml
  <properties>
    <cucumber.version>7.34.9</cucumber.version>
    <junit.platform.version>1.14.2</junit.platform.version>
  </properties>

  <dependencies>
    <dependency>
      <groupId>io.cucumber</groupId>
      <artifactId>cucumber-java</artifactId>
      <version>${cucumber.version}</version>
      <scope>test</scope>
    </dependency>
    <dependency>
      <groupId>io.cucumber</groupId>
      <artifactId>cucumber-junit-platform-engine</artifactId>
      <version>${cucumber.version}</version>
      <scope>test</scope>
    </dependency>
    <dependency>
      <groupId>org.junit.platform</groupId>
      <artifactId>junit-platform-suite</artifactId>
      <version>${junit.platform.version}</version>
      <scope>test</scope>
    </dependency>
  </dependencies>

  <build>
    <plugins>
      <plugin>
        <groupId>org.apache.maven.plugins</groupId>
        <artifactId>maven-surefire-plugin</artifactId>
        <version>3.6.1</version>
      </plugin>
    </plugins>
  </build>
```

Cucumber 8.x requires explicit `com.fasterxml.jackson.core:jackson-databind` and
`com.fasterxml.jackson.datatype:jackson-datatype-jdk8` test dependencies when the
JSON plugin is enabled.

## 2. Add the Suite runner

For IDE runs and plain `mvn test`, put `RunCucumberTest.java` under
`src/test/java/com/example/pricing/`. Adjust the package and glue names here
and in the commands below. The suite discovers permanent features in `givn/specs/`.

```java
package com.example.pricing;

import static io.cucumber.junit.platform.engine.Constants.GLUE_PROPERTY_NAME;

import org.junit.platform.suite.api.ConfigurationParameter;
import org.junit.platform.suite.api.IncludeEngines;
import org.junit.platform.suite.api.SelectDirectories;
import org.junit.platform.suite.api.Suite;

@Suite
@IncludeEngines("cucumber")
@SelectDirectories("givn/specs")
@ConfigurationParameter(key = GLUE_PROPERTY_NAME, value = "com.example.pricing.steps")
public class RunCucumberTest {
}
```

## 3. Bind regular steps to existing code

This small example assumes a `PriceCalculator` with an `int total(int quantity,
int price)` method. Put `PriceSteps.java` in the suite's `steps/` subdirectory.
The fields hold one scenario's inputs and result.

```java
package com.example.pricing.steps;

import com.example.pricing.PriceCalculator;
import io.cucumber.java.en.Given;
import io.cucumber.java.en.Then;
import io.cucumber.java.en.When;

public class PriceSteps {
    private final PriceCalculator calculator = new PriceCalculator();
    private int quantity;
    private int actual;

    @Given("a quantity of {int}")
    public void aQuantityOf(int quantity) {
        this.quantity = quantity;
    }

    @When("the price is {int}")
    public void thePriceIs(int price) {
        this.actual = calculator.total(quantity, price);
    }

    @Then("the total is {int}")
    public void theTotalIs(int expected) {
        if (expected != actual) {
            throw new AssertionError("expected total " + expected + " but was " + actual);
        }
    }
}
```

## 4. Configure `givn/commands.yaml`

Pass the absolute path in `GIVN_FEATURES` unchanged. The tag filters split that
selection between the two commands. Both convert Cucumber JSON into the four
counts in `GIVN_RESULT_FILE` even when a scenario fails, preserving Maven's
failure status. See the [runner protocol](reference.md#testrunner-protocol).

```yaml
verify:
  command: >-
    mvn -q test
    -Dcucumber.features="$GIVN_FEATURES"
    -Dcucumber.glue="com.example.pricing.steps"
    -Dcucumber.filter.tags="not @e2e"
    -Dcucumber.plugin="json:target/cucumber.json"
    -Dsurefire.includeJUnit5Engines=cucumber;
    status=$?;
    givn test-result --cucumber-json target/cucumber.json || status=$?;
    exit $status
  e2e_command: >-
    mvn -q test
    -Dcucumber.features="$GIVN_FEATURES"
    -Dcucumber.glue="com.example.pricing.steps"
    -Dcucumber.filter.tags="@e2e"
    -Dcucumber.plugin="json:target/cucumber.json"
    -Dsurefire.includeJUnit5Engines=cucumber;
    status=$?;
    givn test-result --cucumber-json target/cucumber.json || status=$?;
    exit $status
```

The engine filter runs Cucumber directly, skipping both Jupiter tests and the
Suite runner. Set `cucumber.glue` explicitly because the Suite annotations
aren't applied. Keep this filter on the Givn commands, not in the global POM.

## 5. Measure coverage with JaCoCo

Add the JaCoCo plugin to the same `<build><plugins>` block. The scripts invoke
its goals directly, so no execution bindings are needed.

```xml
<plugin>
  <groupId>org.jacoco</groupId>
  <artifactId>jacoco-maven-plugin</artifactId>
  <version>0.8.16</version>
</plugin>
```

Givn reads Cobertura XML. Save this converter as `scripts/jacoco2cobertura.py`;
it copies line and branch counters into the fields Givn validates.

```python
#!/usr/bin/env python3
import sys
import xml.etree.ElementTree as ET


def main(source: str, destination: str) -> None:
    jacoco = ET.parse(source).getroot()
    coverage = ET.Element("coverage", version="1", timestamp="0")
    packages = ET.SubElement(coverage, "packages")
    lines_valid = lines_covered = 0
    branches_valid = branches_covered = 0

    for package in jacoco.findall("package"):
        pkg = ET.SubElement(packages, "package", name=package.get("name", ""))
        classes = ET.SubElement(pkg, "classes")
        for sourcefile in package.findall("sourcefile"):
            filename = sourcefile.get("name", "")
            cls = ET.SubElement(classes, "class", name=filename, filename=filename)
            lines = ET.SubElement(cls, "lines")
            for line in sourcefile.findall("line"):
                covered = int(line.get("ci", "0")) > 0
                lines_valid += 1
                lines_covered += covered
                branches_covered += int(line.get("cb", "0"))
                branches_valid += int(line.get("cb", "0")) + int(line.get("mb", "0"))
                ET.SubElement(
                    lines,
                    "line",
                    number=line.get("nr", "0"),
                    hits="1" if covered else "0",
                )

    coverage.set(
        "line-rate", f"{lines_covered / lines_valid:.6f}" if lines_valid else "0"
    )
    coverage.set(
        "branch-rate",
        f"{branches_covered / branches_valid:.6f}" if branches_valid else "0",
    )
    coverage.set("lines-covered", str(lines_covered))
    coverage.set("lines-valid", str(lines_valid))
    coverage.set("branches-covered", str(branches_covered))
    coverage.set("branches-valid", str(branches_valid))
    ET.ElementTree(coverage).write(destination, encoding="utf-8", xml_declaration=True)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit(f"usage: {sys.argv[0]} <jacoco.xml> <cobertura.xml>")
    main(sys.argv[1], sys.argv[2])
```

Write `measure-coverage.sh`:

```sh
#!/usr/bin/env sh
set -eu
mkdir -p coverage

mvn -q clean jacoco:prepare-agent test jacoco:report \
  -Djacoco.destFile=coverage/non-e2e.exec \
  -Djacoco.dataFile=coverage/non-e2e.exec \
  -Dcucumber.features="$GIVN_FEATURES" \
  -Dcucumber.glue="com.example.pricing.steps" \
  -Dcucumber.filter.tags="not @e2e" \
  -Dcucumber.plugin="json:target/cucumber-regular.json" \
  -Dsurefire.includeJUnit5Engines=cucumber
python3 scripts/jacoco2cobertura.py \
  target/site/jacoco/jacoco.xml "$GIVN_COVERAGE_NON_E2E_PATH"

mvn -q clean jacoco:prepare-agent test jacoco:report \
  -Djacoco.destFile=coverage/e2e.exec \
  -Djacoco.dataFile=coverage/e2e.exec \
  -Dcucumber.features="$GIVN_FEATURES" \
  -Dcucumber.glue="com.example.pricing.steps" \
  -Dcucumber.filter.tags="@e2e" \
  -Dcucumber.plugin="json:target/cucumber-e2e.json" \
  -Dsurefire.includeJUnit5Engines=cucumber
python3 scripts/jacoco2cobertura.py \
  target/site/jacoco/jacoco.xml "$GIVN_COVERAGE_E2E_PATH"
```

Write `merge-coverages.sh` to merge both execution files and emit the merged
Cobertura report:

```sh
#!/usr/bin/env sh
set -eu
mkdir -p coverage

JACOCO_VERSION=0.8.16
JACOCO_JAR=coverage/jacococli.jar
if [ ! -f "$JACOCO_JAR" ]; then
  curl -fsSL \
    "https://repo1.maven.org/maven2/org/jacoco/org.jacoco.cli/${JACOCO_VERSION}/org.jacoco.cli-${JACOCO_VERSION}-nodeps.jar" \
    -o "$JACOCO_JAR"
fi

java -jar "$JACOCO_JAR" merge \
  coverage/non-e2e.exec coverage/e2e.exec \
  --destfile coverage/merged.exec
java -jar "$JACOCO_JAR" report coverage/merged.exec \
  --classfiles target/classes \
  --sourcefiles src/main/java \
  --xml coverage/jacoco-merged.xml
python3 scripts/jacoco2cobertura.py \
  coverage/jacoco-merged.xml "$GIVN_COVERAGE_OUTPUT_PATH"
```

Run `chmod +x measure-coverage.sh merge-coverages.sh`, then add this block to
`givn/commands.yaml` alongside `verify`:

```yaml
coverage:
  measure_command: "./measure-coverage.sh"
  merge_command: "./merge-coverages.sh"
  non_e2e_path: "coverage/non-e2e-cobertura.xml"
  e2e_path: "coverage/e2e-cobertura.xml"
  output_path: "coverage/cobertura-coverage.xml"
```

`measure-coverage.sh` assumes the corpus has `@e2e` scenarios. The archive
coverage gate requires two distinct reports and a merged report; it blocks when
either level produces no measured lines.

Add build output and coverage data to `.gitignore`:

```gitignore
target/
coverage/*.exec
coverage/*.jar
coverage/jacoco-merged.xml
```

## Common failures

| Symptom | Cause | Fix |
| --- | --- | --- |
| `GIVN_RESULT_FILE is not set` | The command ran outside a Givn hook. | Run through `givn check tasks`, `givn archive`, or a configured hook. |
| Cucumber runs every feature twice | `cucumber.features` is set while Surefire also evaluates the Suite class. | Keep `-Dsurefire.includeJUnit5Engines=cucumber`. |
| `No features found` | `GIVN_FEATURES` is empty or the path is relative to another directory. | Pass the absolute path without changing `$GIVN_FEATURES`. |
| The build passes with undefined or pending steps | The command reports only the Cucumber exit code. | Keep `givn test-result --cucumber-json`; it counts undefined and pending scenarios as failed. |
| Coverage gate reports zero measured lines | JaCoCo report was generated before the test run or classes were missing. | Keep `jacoco:prepare-agent` before `test` and `jacoco:report` after it. |

*[Documentation index](INDEX.md)*
