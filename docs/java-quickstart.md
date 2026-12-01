# Java/Maven quick start

This guide wires a Java project to Givn with Maven, Cucumber-JVM, and the JUnit
Platform Suite. It covers the runner, the two test levels, the four-count
result contract, and the JaCoCo coverage recipe.

The testrunner protocol is in [Reference](reference.md#testrunner-protocol) and in
`givn instructions testrunner`. Givn calls the commands in
`givn/commands.yaml` and reads the four-count result from `GIVN_RESULT_FILE`;
it does not parse Cucumber JSON during a check. When the runner already writes
a Cucumber JSON report, `givn test-result --cucumber-json <path>` derives the
four counts and writes them to `GIVN_RESULT_FILE`.

Run `givn init` first if the repository has no `givn/` directory. The pom targets
Java 21; change `maven.compiler.release` for another supported JDK.

## Project layout

```text
price-calculator/
├── pom.xml
├── givn/
│   ├── commands.yaml
│   ├── config.yaml
│   └── specs/
│       └── pricing/
│           └── calculate-price.feature
├── scripts/
│   └── jacoco2cobertura.py
├── src/
│   ├── main/java/com/example/pricing/PriceCalculator.java
│   └── test/java/com/example/pricing/
│       ├── RunCucumberTest.java
│       └── steps/PriceSteps.java
├── measure-coverage.sh
└── merge-coverages.sh
```

Keep the permanent corpus under `givn/specs/`. Givn passes the selected delta or
the merged corpus through `GIVN_FEATURES`, so the runner must not hardcode
`givn/specs`.

## 1. Add the Maven dependencies

```xml
<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0"
         xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
         xsi:schemaLocation="http://maven.apache.org/POM/4.0.0 https://maven.apache.org/xsd/maven-4.0.0.xsd">
  <modelVersion>4.0.0</modelVersion>

  <groupId>com.example</groupId>
  <artifactId>price-calculator</artifactId>
  <version>1.0.0</version>

  <properties>
    <maven.compiler.release>21</maven.compiler.release>
    <project.build.sourceEncoding>UTF-8</project.build.sourceEncoding>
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
        <configuration>
          <includes>
            <include>**/*Test.java</include>
          </includes>
        </configuration>
      </plugin>
    </plugins>
  </build>
</project>
```

Cucumber 7.34.9 is the last 7.x line. Cucumber 8.x requires an explicit Jackson
dependency when the JSON plugin is enabled; add
`com.fasterxml.jackson.core:jackson-databind` and
`com.fasterxml.jackson.datatype:jackson-datatype-jdk8` with test scope before
upgrading.

## 2. Add the Suite runner

`@SelectDirectories` points at the permanent corpus for IDE runs and plain
`mvn test`. Givn runs pass `cucumber.features` with the selected absolute path,
which overrides the Suite selectors.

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

## 3. Add a step definition and the product class

```java
package com.example.pricing;

public class PriceCalculator {
    public int total(int quantity, int price) {
        if (quantity < 0 || price < 0) {
            throw new IllegalArgumentException("negative input");
        }
        return quantity * price;
    }
}
```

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

Each command runs the selected corpus, selects one test level with a tag filter, writes
a Cucumber JSON report, and then writes `GIVN_RESULT_FILE` through
`givn test-result --cucumber-json`. The status capture keeps the result file
written when Maven fails a scenario.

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

`-Dsurefire.includeJUnit5Engines=cucumber` runs the Cucumber engine directly when
`cucumber.features` is set. Without it, Surefire also evaluates the Suite class
and can execute the selected corpus twice. `cucumber.glue` replaces the Suite
annotation because `cucumber.features` ignores all discovery selectors,
including the Suite's `@ConfigurationParameter`.

Run the `non_e2e` test level by hand:

```sh
export GIVN_FEATURES="$PWD/givn/specs"
export GIVN_RESULT_FILE="$PWD/result.json"
mvn -q test \
  -Dcucumber.features="$GIVN_FEATURES" \
  -Dcucumber.glue="com.example.pricing.steps" \
  -Dcucumber.filter.tags="not @e2e" \
  -Dcucumber.plugin="json:target/cucumber.json" \
  -Dsurefire.includeJUnit5Engines=cucumber
givn test-result --cucumber-json target/cucumber.json
cat result.json
```

The file holds four integers:

```json
{"total": 4, "passed": 3, "failed": 0, "skipped": 1}
```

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

Givn reads Cobertura XML. Save this converter as
`scripts/jacoco2cobertura.py`. It copies the line and branch counters from the
JaCoCo report and writes the Cobertura fields Givn validates.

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

Write `merge-coverages.sh`. The JaCoCo CLI merges the two execution data files,
and the converter writes the merged Cobertura report.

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

Configure both coverage commands:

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
either test level produces no measured lines.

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
