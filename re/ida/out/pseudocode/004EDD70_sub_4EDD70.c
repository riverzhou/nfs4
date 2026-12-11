int __userpurge sub_4EDD70@<eax>(const char *a1@<eax>, int a2@<edx>, _DWORD *a3@<ecx>, int a4@<ebx>, int a5)
{
  int result; // eax
  _BYTE v6[380]; // [esp+0h] [ebp-13Eh] BYREF
  int v7; // [esp+17Ch] [ebp+3Eh]
  int v8; // [esp+180h] [ebp+42h]
  int v9; // [esp+184h] [ebp+46h]
  int v10; // [esp+188h] [ebp+4Ah]
  const char *v11; // [esp+18Ch] [ebp+4Eh]
  int v12; // [esp+190h] [ebp+52h]
  int v13; // [esp+194h] [ebp+56h]
  int v14; // [esp+198h] [ebp+5Ah]
  int v15; // [esp+19Ch] [ebp+5Eh]
  _DWORD *v16; // [esp+1A0h] [ebp+62h]
  int i; // [esp+1A4h] [ebp+66h]
  int v18; // [esp+1A8h] [ebp+6Ah]
  int v19; // [esp+1ACh] [ebp+6Eh]
  int v20; // [esp+1B4h] [ebp+76h]
  int v21; // [esp+1B8h] [ebp+7Ah] BYREF

  v11 = a1;
  v14 = a2;
  v15 = a4;
  v16 = a3;
  v13 = 0;
  *a3 = 0;
  v19 = v14;
  sprintf_(v6, "%s.viv", v11);
  v18 = sub_510620();
  sub_510890(&v21, aCarFce_0);
  if ( v21 != 0 )
  {
    fseek_();
    fseek_();
    fread_(v12, 4);
    fseek_();
    fseek_();
    fread_(v12, 64);
    fseek_();
    fseek_();
    fread_(v12, 12);
    sub_510850();
    for ( i = 0; i < v15 && i < 16; ++i )
    {
      v7 = (unsigned __int8)v6[4 * i + 300];
      v8 = (unsigned __int8)v6[4 * i + 301];
      v9 = (unsigned __int8)v6[4 * i + 302];
      v10 = (unsigned __int8)v6[4 * i + 303];
      sub_4EE210();
      *(_BYTE *)(4 * i + v19) = v6[364];
      *(_BYTE *)(4 * i + v19 + 1) = v6[368];
      *(_BYTE *)(4 * i + v19 + 2) = v6[372];
      *(_BYTE *)(4 * i + v19 + 3) = v6[376];
    }
    result = v20;
    *v16 = v20;
  }
  else
  {
    sub_510850();
    return sub_44F140(9, 1, "%s(%d)\n", aNfs4GameMrcC, 676);
  }
  return result;
}
