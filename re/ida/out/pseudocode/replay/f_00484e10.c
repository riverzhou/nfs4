// string '%sreplay.rp4' @ 005961a8
int __usercall sub_484E10@<eax>(_BYTE *a1@<eax>)
{
  const char *v1; // eax
  int result; // eax
  int v3; // ecx
  const char *v4; // eax
  int v5; // ecx
  const char *v6; // eax
  int v7; // ecx
  const char *v8; // eax
  const char *v9; // eax
  int v11; // [esp+4h] [ebp-10h]
  int v12; // [esp+Ch] [ebp-8h]
  int v13; // [esp+10h] [ebp-4h]

  if ( *a1 == 0 )
  {
    v1 = (const char *)sub_4FC9D0();
    sprintf_(a1, "%sreplay.rp4", v1);
  }
  result = sub_547DE0();
  if ( result != 0 )
  {
    result = sub_548640(a1);
    v11 = result;
    if ( result != 0 )
    {
      v12 = -1;
      switch ( *(_DWORD *)(result + 4080) )
      {
        case 0:
          v12 = 780;
          break;
        case 1:
          v12 = 781;
          break;
        case 2:
          v12 = 782;
          break;
        case 3:
          v12 = 783;
          break;
        case 4:
          v12 = 481;
          break;
        default:
          break;
      }
      if ( *(_DWORD *)(result + 4320) <= 0x12u && v12 > 0 && sub_4C6D80() != 0 && sub_4C6E30() != 0 )
      {
        v13 = *(_DWORD *)(v11 + 112 * *(_DWORD *)(v11 + 4384) + 4468);
        v4 = (const char *)sub_530080(v3);
        sprintf_(&byte_726EF0, "%s", v4);
        v6 = (const char *)sub_530080(v5);
        sprintf_(&unk_726F68, "%d %s", *(_DWORD *)(v11 + 4328), v6);
        v8 = (const char *)sub_530080(v7);
        sprintf_(&unk_726FE0, "%s", v8);
        v9 = (const char *)sub_472590(v13);
        sprintf_(&unk_727058, "%s", v9);
      }
      return sub_545B30(v3);
    }
  }
  return result;
}
