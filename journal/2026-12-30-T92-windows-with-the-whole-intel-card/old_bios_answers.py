"""T92: turns dockurr/windows' unattended answers for Windows 10 LTSC into ones for a PC with an old BIOS.

The image's own answers always make a GPT disk, which Windows Setup refuses in old-BIOS mode. These make one
active partition instead.

    python3 old_bios_answers.py win10x64-ltsc.xml >answers.xml
"""
import re
import sys

text = open(sys.argv[1], encoding="utf-8").read()


def swap(pattern, new):
    global text
    text, times = re.subn(pattern, new, text, flags=re.S)
    assert times == 1, (pattern, times)


swap(r"<CreatePartitions>.*</CreatePartitions>", """<CreatePartitions>
            <CreatePartition wcm:action="add">
              <Order>1</Order>
              <Type>Primary</Type>
              <Extend>true</Extend>
            </CreatePartition>
          </CreatePartitions>""")
swap(r"<ModifyPartitions>.*</ModifyPartitions>", """<ModifyPartitions>
            <ModifyPartition wcm:action="add">
              <Order>1</Order>
              <PartitionID>1</PartitionID>
              <Active>true</Active>
              <Label>Windows</Label>
              <Letter>C</Letter>
              <Format>NTFS</Format>
            </ModifyPartition>
          </ModifyPartitions>""")
swap(r"(<InstallTo>.*?<PartitionID>)3(</PartitionID>)", r"\g<1>1\2")
sys.stdout.write(text)
