Option Explicit
' Out-of-SLA host interop — excluded from M2 office-shaped % (yonkov #14 pattern)
Public Sub SendFileAsAttachment()
    Dim OLApp As Object
    Dim OLMail As Object
    Set OLApp = CreateObject("Outlook.Application")
    Set OLMail = OLApp.CreateItem(0)
End Sub
