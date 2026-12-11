int sub_4F82A0()
{
  int result; // eax
  int v1; // eax
  int v2; // eax
  int v3; // eax
  char v4; // [esp-Ch] [ebp-Ch]

  CloseHandle(hObject);
  result = dword_825820;
  hObject = nullptr;
  switch ( dword_825820 )
  {
    case 1:
    case 2:
    case 3:
      result = sub_431790();
      break;
    case 4:
      v1 = sub_466DF0(0);
      v2 = sub_466E00(v1);
      v3 = sub_466E00(v2);
      result = spawnl_(1, v3, v4);
      break;
    default:
      return result;
  }
  return result;
}
