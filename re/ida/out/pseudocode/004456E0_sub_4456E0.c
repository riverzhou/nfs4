int __usercall sub_4456E0@<eax>(int a1@<eax>, int a2@<ecx>)
{
  int v2; // eax
  int v3; // eax
  int v4; // eax
  int v5; // eax
  const char *v6; // eax
  int v7; // eax
  int v8; // eax
  int v9; // eax
  int v10; // eax
  int result; // eax
  int v12; // [esp-Ch] [ebp-114h]
  int v13; // [esp-Ch] [ebp-114h]
  int v14; // [esp-Ch] [ebp-114h]
  int v15; // [esp-Ch] [ebp-114h]
  int v16; // [esp-4h] [ebp-10Ch]
  char v17[260]; // [esp+0h] [ebp-108h] BYREF
  int v18; // [esp+104h] [ebp-4h]

  v18 = a1;
  if ( (dword_7C4D30 & 2) != 0 )
  {
    if ( dword_7C4D34 >= 15 )
    {
      if ( dword_7C4D34 > 20 )
      {
        v6 = (const char *)sub_4FC9D0(*(_DWORD *)v17);
        sprintf_(v17, "%sknoc\\car.viv", v6);
      }
      else
      {
        v4 = sub_472780();
        v5 = sub_472720(v4);
        v13 = sub_4FC9D0(v5);
        sprintf_(v17, aStrafficPursui, v13);
      }
    }
    else
    {
      v2 = sub_472780();
      v3 = sub_472720(v2);
      v12 = sub_4FC9D0(v3);
      sprintf_(v17, aStrafficSSViv, v12);
    }
  }
  else if ( *(_DWORD *)(v18 + 20) > 0x31u )
  {
    if ( *(int *)(v18 + 20) < 500 || *(int *)(v18 + 20) > 599 )
    {
      v9 = sub_472780();
      v10 = sub_472720(v9);
      v15 = sub_4FC9D0(v10);
      sprintf_(v17, aStrafficSSViv_0, v15);
    }
    else
    {
      v7 = sub_472780();
      v8 = sub_472720(v7);
      v14 = sub_4FC9D0(v8);
      sprintf_(v17, aStrafficPursui_0, v14);
    }
  }
  else
  {
    sub_472690(a2, v17);
    v16 = sub_472780();
    sprintf_(&v17[strlen(v17)], aSViv, v16);
  }
  result = sub_548540(*(_DWORD *)v17);
  dword_661A5C = result;
  return result;
}
