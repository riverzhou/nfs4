int __usercall sub_4F8610@<eax>(int a1@<eax>, HMODULE a2@<edx>)
{
  int result; // eax

  switch ( a1 )
  {
    case 0:
      if ( a2 == (HMODULE)-1 )
      {
        dword_825DE0 = (int)sub_4F85E0;
      }
      else
      {
        dword_825DE0 = (int)GetProcAddress(a2, aNpsdllCheckver);
        if ( dword_825DE0 == 0 )
          dword_825DE0 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825DE4 = (int)sub_4F85E0;
      }
      else
      {
        dword_825DE4 = (int)GetProcAddress(a2, aNpsconnecttose);
        if ( dword_825DE4 == 0 )
          dword_825DE4 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825DE8 = (int)sub_4F85E0;
      }
      else
      {
        dword_825DE8 = (int)GetProcAddress(a2, aNpsinitidlecal);
        if ( dword_825DE8 == 0 )
          dword_825DE8 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825DEC = (int)sub_4F85E0;
      }
      else
      {
        dword_825DEC = (int)GetProcAddress(a2, aNpsaddcommchan);
        if ( dword_825DEC == 0 )
          dword_825DEC = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825DF0 = (int)sub_4F85E0;
      }
      else
      {
        dword_825DF0 = (int)GetProcAddress(a2, aNpsaddcommchan_0);
        if ( dword_825DF0 == 0 )
          dword_825DF0 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825DF4 = (int)sub_4F85E0;
      }
      else
      {
        dword_825DF4 = (int)GetProcAddress(a2, aNpsrequestslot);
        if ( dword_825DF4 == 0 )
          dword_825DF4 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825DF8 = (int)sub_4F85E0;
      }
      else
      {
        dword_825DF8 = (int)GetProcAddress(a2, aNpsfreeslotpos);
        if ( dword_825DF8 == 0 )
          dword_825DF8 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825DFC = (int)sub_4F85E0;
      }
      else
      {
        dword_825DFC = (int)GetProcAddress(a2, aNpssetchannelc);
        if ( dword_825DFC == 0 )
          dword_825DFC = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E00 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E00 = (int)GetProcAddress(a2, aNpsgetslotlist);
        if ( dword_825E00 == 0 )
          dword_825E00 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E04 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E04 = (int)GetProcAddress(a2, aNpsquerycommch);
        if ( dword_825E04 == 0 )
          dword_825E04 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E08 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E08 = (int)GetProcAddress(a2, aNpsclosecommch);
        if ( dword_825E08 == 0 )
          dword_825E08 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E0C = (int)sub_4F85E0;
      }
      else
      {
        dword_825E0C = (int)GetProcAddress(a2, aNpslogoffserve);
        if ( dword_825E0C == 0 )
          dword_825E0C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E10 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E10 = (int)GetProcAddress(a2, aNpsgetuserlist);
        if ( dword_825E10 == 0 )
          dword_825E10 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E14 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E14 = (int)GetProcAddress(a2, aNpsstartgame);
        if ( dword_825E14 == 0 )
          dword_825E14 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E1C = (int)sub_4F85E0;
      }
      else
      {
        dword_825E1C = (int)GetProcAddress(a2, aNpsgetmyuserda);
        if ( dword_825E1C == 0 )
          dword_825E1C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E20 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E20 = (int)GetProcAddress(a2, aNpssetmyuserda);
        if ( dword_825E20 == 0 )
          dword_825E20 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E38 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E38 = (int)GetProcAddress(a2, aNpsgetuserdata);
        if ( dword_825E38 == 0 )
          dword_825E38 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E24 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E24 = (int)GetProcAddress(a2, aNpssendmessage);
        if ( dword_825E24 == 0 )
          dword_825E24 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E28 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E28 = (int)GetProcAddress(a2, aNpssendloggedm);
        if ( dword_825E28 == 0 )
          dword_825E28 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E2C = (int)sub_4F85E0;
      }
      else
      {
        dword_825E2C = (int)GetProcAddress(a2, aNpssendcommand);
        if ( dword_825E2C == 0 )
          dword_825E2C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E30 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E30 = (int)GetProcAddress(a2, aNpsgetusercoun);
        if ( dword_825E30 == 0 )
          dword_825E30 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E34 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E34 = (int)GetProcAddress(a2, aNpsgetcommchan);
        if ( dword_825E34 == 0 )
          dword_825E34 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E3C = (int)sub_4F85E0;
      }
      else
      {
        dword_825E3C = (int)GetProcAddress(a2, aNpsgetlastcomm);
        if ( dword_825E3C == 0 )
          dword_825E3C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E44 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E44 = (int)GetProcAddress(a2, aNpsinitializec);
        if ( dword_825E44 == 0 )
          dword_825E44 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E48 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E48 = (int)GetProcAddress(a2, aNpsgetcommprof);
        if ( dword_825E48 == 0 )
          dword_825E48 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E18 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E18 = (int)GetProcAddress(a2, aNpsstartgamese);
        if ( dword_825E18 == 0 )
          dword_825E18 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E40 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E40 = (int)GetProcAddress(a2, aNpsgetusersons);
        if ( dword_825E40 == 0 )
          dword_825E40 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E80 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E80 = (int)GetProcAddress(a2, aNpsgetrifflist);
        if ( dword_825E80 == 0 )
          dword_825E80 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E84 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E84 = (int)GetProcAddress(a2, aNpsgetserverin);
        if ( dword_825E84 == 0 )
          dword_825E84 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E4C = (int)sub_4F85E0;
      }
      else
      {
        dword_825E4C = (int)GetProcAddress(a2, aNpsgetreadylis);
        if ( dword_825E4C == 0 )
          dword_825E4C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E88 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E88 = (int)GetProcAddress(a2, aNpssetcommchan);
        if ( dword_825E88 == 0 )
          dword_825E88 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E8C = (int)sub_4F85E0;
      }
      else
      {
        dword_825E8C = (int)GetProcAddress(a2, aNpssetserverfl);
        if ( dword_825E8C == 0 )
          dword_825E8C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E50 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E50 = (int)GetProcAddress(a2, aNpsreadgamemes);
        if ( dword_825E50 == 0 )
          dword_825E50 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E54 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E54 = (int)GetProcAddress(a2, aNpsgetserverli);
        if ( dword_825E54 == 0 )
          dword_825E54 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E58 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E58 = (int)GetProcAddress(a2, aNpssetheartbea);
        if ( dword_825E58 == 0 )
          dword_825E58 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E5C = (int)sub_4F85E0;
      }
      else
      {
        dword_825E5C = (int)GetProcAddress(a2, aNpsgetheartbea);
        if ( dword_825E5C == 0 )
          dword_825E5C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E60 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E60 = (int)GetProcAddress(a2, aNpssetcommchan_0);
        if ( dword_825E60 == 0 )
          dword_825E60 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E64 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E64 = (int)GetProcAddress(a2, aNpsgetcommchan_0);
        if ( dword_825E64 == 0 )
          dword_825E64 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E68 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E68 = (int)GetProcAddress(a2, aNpssendfiletop);
        if ( dword_825E68 == 0 )
          dword_825E68 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E6C = (int)sub_4F85E0;
      }
      else
      {
        dword_825E6C = (int)GetProcAddress(a2, aNpsbootuserfro);
        if ( dword_825E6C == 0 )
          dword_825E6C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E70 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E70 = (int)GetProcAddress(a2, aNpslocateplaye);
        if ( dword_825E70 == 0 )
          dword_825E70 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E74 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E74 = (int)GetProcAddress(a2, aNpsterminatega);
        if ( dword_825E74 == 0 )
          dword_825E74 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E78 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E78 = (int)GetProcAddress(a2, aNpsgetgameserv);
        if ( dword_825E78 == 0 )
          dword_825E78 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E7C = (int)sub_4F85E0;
      }
      else
      {
        dword_825E7C = (int)GetProcAddress(a2, aNpsstartgamese_0);
        if ( dword_825E7C == 0 )
          dword_825E7C = (int)sub_4F85C0;
      }
      if ( a2 != (HMODULE)-1 )
      {
        dword_825E90 = (int)GetProcAddress(a2, aNpssettimeoutr);
        if ( dword_825E90 == 0 )
          dword_825E90 = (int)sub_4F85C0;
        goto LABEL_695;
      }
      dword_825E90 = (int)sub_4F85E0;
      result = -1;
      break;
    case 1:
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E94 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E94 = (int)GetProcAddress(a2, aNpsuserlogin);
        if ( dword_825E94 == 0 )
          dword_825E94 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E98 = (int)sub_4F85E0;
      }
      else
      {
        dword_825E98 = (int)GetProcAddress(a2, aNpslogoutuser);
        if ( dword_825E98 == 0 )
          dword_825E98 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825E9C = (int)sub_4F85E0;
      }
      else
      {
        dword_825E9C = (int)GetProcAddress(a2, aNpslogoutgameu);
        if ( dword_825E9C == 0 )
          dword_825E9C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825EA0 = (int)sub_4F85E0;
      }
      else
      {
        dword_825EA0 = (int)GetProcAddress(a2, aNpscreateeaacc);
        if ( dword_825EA0 == 0 )
          dword_825EA0 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825EA4 = (int)sub_4F85E0;
      }
      else
      {
        dword_825EA4 = (int)GetProcAddress(a2, aNpsupdateeaacc);
        if ( dword_825EA4 == 0 )
          dword_825EA4 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825EA8 = (int)sub_4F85E0;
      }
      else
      {
        dword_825EA8 = (int)GetProcAddress(a2, aNpsgetfirstgam);
        if ( dword_825EA8 == 0 )
          dword_825EA8 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825EAC = (int)sub_4F85E0;
      }
      else
      {
        dword_825EAC = (int)GetProcAddress(a2, aNpsgetnextgame);
        if ( dword_825EAC == 0 )
          dword_825EAC = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825EB0 = (int)sub_4F85E0;
      }
      else
      {
        dword_825EB0 = (int)GetProcAddress(a2, aNpsselectgamep);
        if ( dword_825EB0 == 0 )
          dword_825EB0 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825EB4 = (int)sub_4F85E0;
      }
      else
      {
        dword_825EB4 = (int)GetProcAddress(a2, aNpscreategamep);
        if ( dword_825EB4 == 0 )
          dword_825EB4 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825EB8 = (int)sub_4F85E0;
      }
      else
      {
        dword_825EB8 = (int)GetProcAddress(a2, aNpsupdategamep);
        if ( dword_825EB8 == 0 )
          dword_825EB8 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825EBC = (int)sub_4F85E0;
      }
      else
      {
        dword_825EBC = (int)GetProcAddress(a2, aNpsdeletegamep);
        if ( dword_825EBC == 0 )
          dword_825EBC = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825EC0 = (int)sub_4F85E0;
      }
      else
      {
        dword_825EC0 = (int)GetProcAddress(a2, aNpsgetpersonai);
        if ( dword_825EC0 == 0 )
          dword_825EC0 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825EC4 = (int)sub_4F85E0;
      }
      else
      {
        dword_825EC4 = (int)GetProcAddress(a2, aNpsgetpersonai_0);
        if ( dword_825EC4 == 0 )
          dword_825EC4 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825EC8 = (int)sub_4F85E0;
      }
      else
      {
        dword_825EC8 = (int)GetProcAddress(a2, aNpsupdategameb);
        if ( dword_825EC8 == 0 )
          dword_825EC8 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825ECC = (int)sub_4F85E0;
      }
      else
      {
        dword_825ECC = (int)GetProcAddress(a2, aNpsgetfirstbud);
        if ( dword_825ECC == 0 )
          dword_825ECC = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825ED0 = (int)sub_4F85E0;
      }
      else
      {
        dword_825ED0 = (int)GetProcAddress(a2, aNpsgetnextbudd);
        if ( dword_825ED0 == 0 )
          dword_825ED0 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825ED4 = (int)sub_4F85E0;
      }
      else
      {
        dword_825ED4 = (int)GetProcAddress(a2, aNpsaddtobuddyl);
        if ( dword_825ED4 == 0 )
          dword_825ED4 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825ED8 = (int)sub_4F85E0;
      }
      else
      {
        dword_825ED8 = (int)GetProcAddress(a2, aNpsaddtobuddyl_0);
        if ( dword_825ED8 == 0 )
          dword_825ED8 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825EDC = (int)sub_4F85E0;
      }
      else
      {
        dword_825EDC = (int)GetProcAddress(a2, aNpsremovefromb);
        if ( dword_825EDC == 0 )
          dword_825EDC = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825EE0 = (int)sub_4F85E0;
      }
      else
      {
        dword_825EE0 = (int)GetProcAddress(a2, aNpsclearbuddyl);
        if ( dword_825EE0 == 0 )
          dword_825EE0 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825EE4 = (int)sub_4F85E0;
      }
      else
      {
        dword_825EE4 = (int)GetProcAddress(a2, aNpsgetbuddyinf);
        if ( dword_825EE4 == 0 )
          dword_825EE4 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825EE8 = (int)sub_4F85E0;
      }
      else
      {
        dword_825EE8 = (int)GetProcAddress(a2, aNpsgetbuddyinf_0);
        if ( dword_825EE8 == 0 )
          dword_825EE8 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825EEC = (int)sub_4F85E0;
      }
      else
      {
        dword_825EEC = (int)GetProcAddress(a2, aNpsgetgamevers);
        if ( dword_825EEC == 0 )
          dword_825EEC = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825EF0 = (int)sub_4F85E0;
      }
      else
      {
        dword_825EF0 = (int)GetProcAddress(a2, aNpsgetnextserv);
        if ( dword_825EF0 == 0 )
          dword_825EF0 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F00 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F00 = (int)GetProcAddress(a2, aNpsgetfirstser);
        if ( dword_825F00 == 0 )
          dword_825F00 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F04 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F04 = (int)GetProcAddress(a2, aNpsgetnextserv_0);
        if ( dword_825F04 == 0 )
          dword_825F04 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825EF4 = (int)sub_4F85E0;
      }
      else
      {
        dword_825EF4 = (int)GetProcAddress(a2, aNpsgetgenerich);
        if ( dword_825EF4 == 0 )
          dword_825EF4 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825EF8 = (int)sub_4F85E0;
      }
      else
      {
        dword_825EF8 = (int)GetProcAddress(a2, aNpsputgenerich);
        if ( dword_825EF8 == 0 )
          dword_825EF8 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F08 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F08 = (int)GetProcAddress(a2, aNpsgetplayerra);
        if ( dword_825F08 == 0 )
          dword_825F08 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F0C = (int)sub_4F85E0;
      }
      else
      {
        dword_825F0C = (int)GetProcAddress(a2, aNpsgetgenericf);
        if ( dword_825F0C == 0 )
          dword_825F0C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F10 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F10 = (int)GetProcAddress(a2, aNpsgetfirsttop);
        if ( dword_825F10 == 0 )
          dword_825F10 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F14 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F14 = (int)GetProcAddress(a2, aNpsgetnexttopp);
        if ( dword_825F14 == 0 )
          dword_825F14 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F18 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F18 = (int)GetProcAddress(a2, aNpsgetfirstlea);
        if ( dword_825F18 == 0 )
          dword_825F18 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F1C = (int)sub_4F85E0;
      }
      else
      {
        dword_825F1C = (int)GetProcAddress(a2, aNpsgetnextlead);
        if ( dword_825F1C == 0 )
          dword_825F1C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F20 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F20 = (int)GetProcAddress(a2, aNpsfilebugrepo);
        if ( dword_825F20 == 0 )
          dword_825F20 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825EFC = (int)sub_4F85E0;
      }
      else
      {
        dword_825EFC = (int)GetProcAddress(a2, aNpsdeletegener);
        if ( dword_825EFC == 0 )
          dword_825EFC = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F24 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F24 = (int)GetProcAddress(a2, aNpsloginclient);
        if ( dword_825F24 == 0 )
          dword_825F24 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F28 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F28 = (int)GetProcAddress(a2, aNpsgetmail);
        if ( dword_825F28 == 0 )
          dword_825F28 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F2C = (int)sub_4F85E0;
      }
      else
      {
        dword_825F2C = (int)GetProcAddress(a2, aNpssendmail);
        if ( dword_825F2C == 0 )
          dword_825F2C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F30 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F30 = (int)GetProcAddress(a2, aNpsgetfirstmai);
        if ( dword_825F30 == 0 )
          dword_825F30 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F34 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F34 = (int)GetProcAddress(a2, aNpsgetnextmail);
        if ( dword_825F34 == 0 )
          dword_825F34 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F38 = (int)sub_4F85E0;
        result = -1;
      }
      else
      {
        dword_825F38 = (int)GetProcAddress(a2, aNpsdeletemail);
        if ( dword_825F38 != 0 )
          goto LABEL_695;
        dword_825F38 = (int)sub_4F85C0;
        result = (int)a2;
      }
      break;
    case 2:
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F3C = (int)sub_4F85E0;
      }
      else
      {
        dword_825F3C = (int)GetProcAddress(a2, aAnalyzeinit);
        if ( dword_825F3C == 0 )
          dword_825F3C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F40 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F40 = (int)GetProcAddress(a2, aAnalyzeclose);
        if ( dword_825F40 == 0 )
          dword_825F40 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F44 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F44 = (int)GetProcAddress(a2, aAnalyzesetinte);
        if ( dword_825F44 == 0 )
          dword_825F44 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F48 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F48 = (int)GetProcAddress(a2, aAnalyzesetprot);
        if ( dword_825F48 == 0 )
          dword_825F48 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F4C = (int)sub_4F85E0;
      }
      else
      {
        dword_825F4C = (int)GetProcAddress(a2, aAnalyzeprotoco);
        if ( dword_825F4C == 0 )
          dword_825F4C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F50 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F50 = (int)GetProcAddress(a2, aAnalyzeprotoco_0);
        if ( dword_825F50 == 0 )
          dword_825F50 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F54 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F54 = (int)GetProcAddress(a2, aAnalyzeprotoco_1);
        if ( dword_825F54 == 0 )
          dword_825F54 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F58 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F58 = (int)GetProcAddress(a2, aAnalyzelatency);
        if ( dword_825F58 == 0 )
          dword_825F58 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F5C = (int)sub_4F85E0;
      }
      else
      {
        dword_825F5C = (int)GetProcAddress(a2, aAnalyzethrough);
        if ( dword_825F5C == 0 )
          dword_825F5C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F60 = (int)sub_4F85E0;
        result = -1;
      }
      else
      {
        dword_825F60 = (int)GetProcAddress(a2, aAnalyzehops);
        if ( dword_825F60 != 0 )
          goto LABEL_695;
        dword_825F60 = (int)sub_4F85C0;
        result = (int)a2;
      }
      break;
    case 3:
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F64 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F64 = (int)GetProcAddress(a2, aSetverbosemode);
        if ( dword_825F64 == 0 )
          dword_825F64 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F68 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F68 = (int)GetProcAddress(a2, aSetlobbymode);
        if ( dword_825F68 == 0 )
          dword_825F68 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F6C = (int)sub_4F85E0;
      }
      else
      {
        dword_825F6C = (int)GetProcAddress(a2, aGetlastnpserro);
        if ( dword_825F6C == 0 )
          dword_825F6C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F70 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F70 = (int)GetProcAddress(a2, aGeterrorstring);
        if ( dword_825F70 == 0 )
          dword_825F70 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F74 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F74 = (int)GetProcAddress(a2, aConnecttolobby);
        if ( dword_825F74 == 0 )
          dword_825F74 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F78 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F78 = (int)GetProcAddress(a2, aDisconnectfrom);
        if ( dword_825F78 == 0 )
          dword_825F78 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F7C = (int)sub_4F85E0;
      }
      else
      {
        dword_825F7C = (int)GetProcAddress(a2, aChangeuserinfo);
        if ( dword_825F7C == 0 )
          dword_825F7C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F80 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F80 = (int)GetProcAddress(a2, aGetlobbyuserin);
        if ( dword_825F80 == 0 )
          dword_825F80 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F84 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F84 = (int)GetProcAddress(a2, aSetlobbyuserin);
        if ( dword_825F84 == 0 )
          dword_825F84 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F88 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F88 = (int)GetProcAddress(a2, aRequestpingupd);
        if ( dword_825F88 == 0 )
          dword_825F88 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F8C = (int)sub_4F85E0;
      }
      else
      {
        dword_825F8C = (int)GetProcAddress(a2, aFindlobbycommi);
        if ( dword_825F8C == 0 )
          dword_825F8C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F90 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F90 = (int)GetProcAddress(a2, aConnecttorooms);
        if ( dword_825F90 == 0 )
          dword_825F90 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F94 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F94 = (int)GetProcAddress(a2, aSetroomservers);
        if ( dword_825F94 == 0 )
          dword_825F94 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F98 = (int)sub_4F85E0;
      }
      else
      {
        dword_825F98 = (int)GetProcAddress(a2, aSetroomclosed);
        if ( dword_825F98 == 0 )
          dword_825F98 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825F9C = (int)sub_4F85E0;
      }
      else
      {
        dword_825F9C = (int)GetProcAddress(a2, aSetlobbyserver);
        if ( dword_825F9C == 0 )
          dword_825F9C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FA0 = (int)sub_4F85E0;
      }
      else
      {
        dword_825FA0 = (int)GetProcAddress(a2, aDisconnectfrom_0);
        if ( dword_825FA0 == 0 )
          dword_825FA0 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FA4 = (int)sub_4F85E0;
      }
      else
      {
        dword_825FA4 = (int)GetProcAddress(a2, aChangetoroom);
        if ( dword_825FA4 == 0 )
          dword_825FA4 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FA8 = (int)sub_4F85E0;
      }
      else
      {
        dword_825FA8 = (int)GetProcAddress(a2, aChangetoroomat);
        if ( dword_825FA8 == 0 )
          dword_825FA8 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FAC = (int)sub_4F85E0;
      }
      else
      {
        dword_825FAC = (int)GetProcAddress(a2, aConnecttorooml);
        if ( dword_825FAC == 0 )
          dword_825FAC = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FB0 = (int)sub_4F85E0;
      }
      else
      {
        dword_825FB0 = (int)GetProcAddress(a2, aChangetocreate);
        if ( dword_825FB0 == 0 )
          dword_825FB0 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FB4 = (int)sub_4F85E0;
      }
      else
      {
        dword_825FB4 = (int)GetProcAddress(a2, aChangetocreate_0);
        if ( dword_825FB4 == 0 )
          dword_825FB4 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FB8 = (int)sub_4F85E0;
      }
      else
      {
        dword_825FB8 = (int)GetProcAddress(a2, aChangeroominfo);
        if ( dword_825FB8 == 0 )
          dword_825FB8 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FBC = (int)sub_4F85E0;
      }
      else
      {
        dword_825FBC = (int)GetProcAddress(a2, aBootuserfromro);
        if ( dword_825FBC == 0 )
          dword_825FBC = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FC0 = (int)sub_4F85E0;
      }
      else
      {
        dword_825FC0 = (int)GetProcAddress(a2, aLeaveroom);
        if ( dword_825FC0 == 0 )
          dword_825FC0 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FC4 = (int)sub_4F85E0;
      }
      else
      {
        dword_825FC4 = (int)GetProcAddress(a2, aSendchattoroom);
        if ( dword_825FC4 == 0 )
          dword_825FC4 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FC8 = (int)sub_4F85E0;
      }
      else
      {
        dword_825FC8 = (int)GetProcAddress(a2, aSendchattouser);
        if ( dword_825FC8 == 0 )
          dword_825FC8 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FCC = (int)sub_4F85E0;
      }
      else
      {
        dword_825FCC = (int)GetProcAddress(a2, aSendchattouser_0);
        if ( dword_825FCC == 0 )
          dword_825FCC = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FD0 = (int)sub_4F85E0;
      }
      else
      {
        dword_825FD0 = (int)GetProcAddress(a2, aSendchattolobb);
        if ( dword_825FD0 == 0 )
          dword_825FD0 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FD4 = (int)sub_4F85E0;
      }
      else
      {
        dword_825FD4 = (int)GetProcAddress(a2, aSendchattobudd);
        if ( dword_825FD4 == 0 )
          dword_825FD4 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FD8 = (int)sub_4F85E0;
      }
      else
      {
        dword_825FD8 = (int)GetProcAddress(a2, aSendloggedchat);
        if ( dword_825FD8 == 0 )
          dword_825FD8 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FDC = (int)sub_4F85E0;
      }
      else
      {
        dword_825FDC = (int)GetProcAddress(a2, aSendloggedchat_0);
        if ( dword_825FDC == 0 )
          dword_825FDC = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FE0 = (int)sub_4F85E0;
      }
      else
      {
        dword_825FE0 = (int)GetProcAddress(a2, aSendloggedchat_1);
        if ( dword_825FE0 == 0 )
          dword_825FE0 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FE4 = (int)sub_4F85E0;
      }
      else
      {
        dword_825FE4 = (int)GetProcAddress(a2, aSendloggedchat_2);
        if ( dword_825FE4 == 0 )
          dword_825FE4 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FE8 = (int)sub_4F85E0;
      }
      else
      {
        dword_825FE8 = (int)GetProcAddress(a2, aSendloggedchat_3);
        if ( dword_825FE8 == 0 )
          dword_825FE8 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FEC = (int)sub_4F85E0;
      }
      else
      {
        dword_825FEC = (int)GetProcAddress(a2, aRoomreadyplaye);
        if ( dword_825FEC == 0 )
          dword_825FEC = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FF0 = (int)sub_4F85E0;
      }
      else
      {
        dword_825FF0 = (int)GetProcAddress(a2, aStartgameserve);
        if ( dword_825FF0 == 0 )
          dword_825FF0 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FF4 = (int)sub_4F85E0;
      }
      else
      {
        dword_825FF4 = (int)GetProcAddress(a2, aGetgameserveri);
        if ( dword_825FF4 == 0 )
          dword_825FF4 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FF8 = (int)sub_4F85E0;
      }
      else
      {
        dword_825FF8 = (int)GetProcAddress(a2, aRegisterchatca);
        if ( dword_825FF8 == 0 )
          dword_825FF8 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FFC = (int)sub_4F85E0;
      }
      else
      {
        dword_825FFC = (int)GetProcAddress(a2, aRegisterlistca);
        if ( dword_825FFC == 0 )
          dword_825FFC = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826000 = (int)sub_4F85E0;
      }
      else
      {
        dword_826000 = (int)GetProcAddress(a2, aRegisterstatus);
        if ( dword_826000 == 0 )
          dword_826000 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826004 = (int)sub_4F85E0;
      }
      else
      {
        dword_826004 = (int)GetProcAddress(a2, aRegisterfindca);
        if ( dword_826004 == 0 )
          dword_826004 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826008 = (int)sub_4F85E0;
      }
      else
      {
        dword_826008 = (int)GetProcAddress(a2, aGetcurrentroom);
        if ( dword_826008 == 0 )
          dword_826008 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_82600C = (int)sub_4F85E0;
      }
      else
      {
        dword_82600C = (int)GetProcAddress(a2, aGetlobbyuserco);
        if ( dword_82600C == 0 )
          dword_82600C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826010 = (int)sub_4F85E0;
      }
      else
      {
        dword_826010 = (int)GetProcAddress(a2, aGetroomserveru);
        if ( dword_826010 == 0 )
          dword_826010 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826014 = (int)sub_4F85E0;
      }
      else
      {
        dword_826014 = (int)GetProcAddress(a2, aGetroomusercou);
        if ( dword_826014 == 0 )
          dword_826014 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826018 = (int)sub_4F85E0;
      }
      else
      {
        dword_826018 = (int)GetProcAddress(a2, aGetfirstlobby);
        if ( dword_826018 == 0 )
          dword_826018 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_825FAC = (int)sub_4F85E0;
      }
      else
      {
        dword_825FAC = (int)GetProcAddress(a2, aConnecttorooml_0);
        if ( dword_825FAC == 0 )
          dword_825FAC = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_82601C = (int)sub_4F85E0;
      }
      else
      {
        dword_82601C = (int)GetProcAddress(a2, aStartsinglepla);
        if ( dword_82601C == 0 )
          dword_82601C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826020 = (int)sub_4F85E0;
      }
      else
      {
        dword_826020 = (int)GetProcAddress(a2, aKickuseroutofs);
        if ( dword_826020 == 0 )
          dword_826020 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826024 = (int)sub_4F85E0;
      }
      else
      {
        dword_826024 = (int)GetProcAddress(a2, aKickuseroutofr);
        if ( dword_826024 == 0 )
          dword_826024 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826028 = (int)sub_4F85E0;
      }
      else
      {
        dword_826028 = (int)GetProcAddress(a2, aSendsystemmess);
        if ( dword_826028 == 0 )
          dword_826028 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_82602C = (int)sub_4F85E0;
      }
      else
      {
        dword_82602C = (int)GetProcAddress(a2, aSendchattoallu);
        if ( dword_82602C == 0 )
          dword_82602C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826030 = (int)sub_4F85E0;
      }
      else
      {
        dword_826030 = (int)GetProcAddress(a2, aSendloggedchat_4);
        if ( dword_826030 == 0 )
          dword_826030 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826034 = (int)sub_4F85E0;
      }
      else
      {
        dword_826034 = (int)GetProcAddress(a2, aExitcommunicat);
        if ( dword_826034 == 0 )
          dword_826034 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826038 = (int)sub_4F85E0;
      }
      else
      {
        dword_826038 = (int)GetProcAddress(a2, aInitcommunicat);
        if ( dword_826038 == 0 )
          dword_826038 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_82603C = (int)sub_4F85E0;
      }
      else
      {
        dword_82603C = (int)GetProcAddress(a2, aNpsclientdllCh);
        if ( dword_82603C == 0 )
          dword_82603C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826040 = (int)sub_4F85E0;
      }
      else
      {
        dword_826040 = (int)GetProcAddress(a2, aGetroomlistfro);
        if ( dword_826040 == 0 )
          dword_826040 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826044 = (int)sub_4F85E0;
      }
      else
      {
        dword_826044 = (int)GetProcAddress(a2, aGetlobbylistfr);
        if ( dword_826044 == 0 )
          dword_826044 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826048 = (int)sub_4F85E0;
      }
      else
      {
        dword_826048 = (int)GetProcAddress(a2, aGetuserlistfro);
        if ( dword_826048 == 0 )
          dword_826048 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_82604C = (int)sub_4F85E0;
      }
      else
      {
        dword_82604C = (int)GetProcAddress(a2, aUpdatelobbylis);
        if ( dword_82604C == 0 )
          dword_82604C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826050 = (int)sub_4F85E0;
      }
      else
      {
        dword_826050 = (int)GetProcAddress(a2, aUpdateroomlist);
        if ( dword_826050 == 0 )
          dword_826050 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826054 = (int)sub_4F85E0;
      }
      else
      {
        dword_826054 = (int)GetProcAddress(a2, aUpdateroomuser);
        if ( dword_826054 == 0 )
          dword_826054 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826058 = (int)sub_4F85E0;
      }
      else
      {
        dword_826058 = (int)GetProcAddress(a2, aGetroomupdate);
        if ( dword_826058 == 0 )
          dword_826058 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_82605C = (int)sub_4F85E0;
      }
      else
      {
        dword_82605C = (int)GetProcAddress(a2, aSetanalyzeconn);
        if ( dword_82605C == 0 )
          dword_82605C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826060 = (int)sub_4F85E0;
      }
      else
      {
        dword_826060 = (int)GetProcAddress(a2, aUpdateroomslot);
        if ( dword_826060 == 0 )
          dword_826060 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826064 = (int)sub_4F85E0;
      }
      else
      {
        dword_826064 = (int)GetProcAddress(a2, aRoomrequestslo);
        if ( dword_826064 == 0 )
          dword_826064 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826068 = (int)sub_4F85E0;
        result = -1;
      }
      else
      {
        dword_826068 = (int)GetProcAddress(a2, aRoomfreeslot);
        if ( dword_826068 != 0 )
          goto LABEL_695;
        dword_826068 = (int)sub_4F85C0;
        result = (int)a2;
      }
      break;
    case 4:
      if ( a2 == (HMODULE)-1 )
      {
        dword_82606C = (int)sub_4F85E0;
      }
      else
      {
        dword_82606C = (int)GetProcAddress(a2, aNpspushEnqpatc);
        if ( dword_82606C == 0 )
          dword_82606C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826070 = (int)sub_4F85E0;
      }
      else
      {
        dword_826070 = (int)GetProcAddress(a2, aNpspushEnqsyst);
        if ( dword_826070 == 0 )
          dword_826070 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826074 = (int (__cdecl *)(_DWORD))sub_4F85E0;
      }
      else
      {
        dword_826074 = (int (__cdecl *)(_DWORD))GetProcAddress(a2, aNpspushDeqpatc);
        if ( dword_826074 == nullptr )
          dword_826074 = (int (__cdecl *)(_DWORD))sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826078 = sub_4F85E0;
      }
      else
      {
        dword_826078 = GetProcAddress(a2, aNpspushStartup);
        if ( dword_826078 == nullptr )
          dword_826078 = sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_82607C = (int)sub_4F85E0;
      }
      else
      {
        dword_82607C = (int)GetProcAddress(a2, aNpspushGetstat);
        if ( dword_82607C == 0 )
          dword_82607C = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826080 = (int (__cdecl *)(_DWORD, _DWORD))sub_4F85E0;
      }
      else
      {
        dword_826080 = (int (__cdecl *)(_DWORD, _DWORD))GetProcAddress(a2, aNpspushGetupda);
        if ( dword_826080 == nullptr )
          dword_826080 = (int (__cdecl *)(_DWORD, _DWORD))sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826084 = (int)sub_4F85E0;
      }
      else
      {
        dword_826084 = (int)GetProcAddress(a2, aNpspushGetpath);
        if ( dword_826084 == 0 )
          dword_826084 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_826088 = (int)sub_4F85E0;
      }
      else
      {
        dword_826088 = (int)GetProcAddress(a2, aNpspushCancel);
        if ( dword_826088 == 0 )
          dword_826088 = (int)sub_4F85C0;
      }
      if ( a2 == (HMODULE)-1 )
      {
        dword_82608C = (int)sub_4F85E0;
        result = -1;
      }
      else
      {
        dword_82608C = (int)GetProcAddress(a2, aNpspushAbort);
        if ( dword_82608C != 0 )
          goto LABEL_695;
        dword_82608C = (int)sub_4F85C0;
        result = (int)a2;
      }
      break;
    case 5:
LABEL_695:
      result = (int)a2;
      break;
    default:
      OutputDebugStringA(aLoadunloadfunc);
      result = -1;
      break;
  }
  return result;
}
