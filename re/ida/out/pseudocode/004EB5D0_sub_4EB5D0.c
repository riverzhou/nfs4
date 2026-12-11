int __usercall sub_4EB5D0@<eax>(int a1@<eax>, int a2@<edx>)
{
  char *v2; // esi
  char *v3; // edi
  char v4; // al
  char v5; // al
  char *v6; // esi
  char *v7; // edi
  char v8; // al
  char v9; // al
  char *v10; // edi
  char *v11; // esi
  char v12; // al
  char v13; // al
  char v15[300]; // [esp+0h] [ebp-278h] BYREF
  char v16; // [esp+12Ch] [ebp-14Ch] BYREF
  int v17; // [esp+258h] [ebp-20h]
  _BYTE *v18; // [esp+25Ch] [ebp-1Ch]
  int v19; // [esp+260h] [ebp-18h]
  _DWORD v20[2]; // [esp+264h] [ebp-14h] BYREF
  int v21; // [esp+26Ch] [ebp-Ch]
  int v22; // [esp+274h] [ebp-4h]

  v21 = a1;
  v17 = a2;
  v19 = sub_4734F0();
  v18 = (_BYTE *)sub_472920();
  *(_BYTE *)(v21 + 1) = *v18;
  v2 = aCarpTxt_1;
  sub_472690(v17, v15);
  sub_4A0540();
  v3 = &v15[strlen(v15)];
  do
  {
    v4 = *v2;
    *v3 = *v2;
    if ( v4 == 0 )
      break;
    v5 = v2[1];
    v2 += 2;
    v3[1] = v5;
    v3 += 2;
  }
  while ( v5 != 0 );
  v6 = v15;
  v7 = &v16;
  do
  {
    v8 = *v6;
    *v7 = *v6;
    if ( v8 == 0 )
      break;
    v9 = v6[1];
    v6 += 2;
    v7[1] = v9;
    v7 += 2;
  }
  while ( v9 != 0 );
  v22 = strrchr_() + 1;
  sprintf_(v22, aCarViv_2);
  dword_821B20 = sub_510620();
  v22 = strrchr_() + 1;
  sub_510890(v20, v22);
  fseek_();
  *(_DWORD *)(v21 + 8) = v20[0];
  *(_DWORD *)(v21 + 4) = *(_DWORD *)(v19 + 888);
  *(_BYTE *)(v21 + 2) = sub_472FD0();
  *(_BYTE *)(v21 + 3) = sub_473030();
  v10 = (char *)&unk_8219E8;
  v11 = (char *)sub_472590();
  do
  {
    v12 = *v11;
    *v10 = *v11;
    if ( v12 == 0 )
      break;
    v13 = v11[1];
    v11 += 2;
    v10[1] = v13;
    v10 += 2;
  }
  while ( v13 != 0 );
  sub_4FB400();
  return v20[1];
}
